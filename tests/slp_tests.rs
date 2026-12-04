use base64::{Engine as _, engine::general_purpose::STANDARD};
use mc_api::Error;
use mc_api::slp::varint::{
    decode_varint, read_packet, read_varint, write_mc_string, write_packet, write_varint_to_vec,
};
use mc_api::slp::{ChatComponent, JavaStatusResponse, SlpClient};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};
use uuid::Uuid;

#[test]
fn chat_component_flattens_and_strips_color_codes() {
    let comp: ChatComponent = serde_json::from_value(json!({
        "text": "§aWelcome ",
        "extra": [
            { "text": "§lHero", "bold": true },
            "!"
        ]
    }))
    .unwrap();
    assert_eq!(comp.to_plain_text(), "§aWelcome §lHero!");
    assert_eq!(comp.to_stripped_text(), "Welcome Hero!");
}

#[tokio::test]
async fn slp_native_java_modern_protocol() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let sample_uuid = Uuid::new_v4();
    let png_bytes = vec![0x89, b'P', b'N', b'G', 1, 2, 3, 4];
    let favicon = format!("data:image/png;base64,{}", STANDARD.encode(&png_bytes));

    let srv = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let _handshake = read_packet(&mut stream).await.unwrap();
        let status_req = read_packet(&mut stream).await.unwrap();
        assert_eq!(status_req, vec![0x00]);

        let status_json = json!({
            "version": { "name": "1.20.4", "protocol": 765 },
            "players": {
                "max": 100,
                "online": 1,
                "sample": [{ "name": "Steve", "id": sample_uuid.hyphenated().to_string() }]
            },
            "description": { "text": "§bHello ", "extra": [{ "text": "Minecraft" }] },
            "favicon": favicon
        })
        .to_string();

        let mut resp = Vec::new();
        write_varint_to_vec(0x00, &mut resp);
        write_mc_string(&status_json, &mut resp);
        write_packet(&mut stream, &resp).await.unwrap();

        let ping_pkt = read_packet(&mut stream).await.unwrap();
        assert_eq!(ping_pkt[0], 0x01);
        write_packet(&mut stream, &ping_pkt).await.unwrap();
    });

    let client = SlpClient::new();
    let report = client.ping_java("127.0.0.1", Some(port)).await.unwrap();
    assert_eq!(report.target.port, port);
    assert!(!report.target.via_srv);
    assert_eq!(report.status.version.protocol, 765);
    assert_eq!(report.status.players.online, 1);
    assert_eq!(
        report.status.description.to_stripped_text(),
        "Hello Minecraft"
    );
    assert_eq!(report.status.decode_favicon_png().unwrap(), Some(png_bytes));
    srv.await.unwrap();
}

#[tokio::test]
async fn slp_native_java_legacy_and_bedrock_raknet() {
    // 1. Java Legacy 1.6 mock server
    let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tcp_port = tcp.local_addr().unwrap().port();
    let tcp_srv = tokio::spawn(async move {
        let (mut stream, _) = tcp.accept().await.unwrap();
        let mut head = [0_u8; 3];
        stream.read_exact(&mut head).await.unwrap();
        assert_eq!(head, [0xFE, 0x01, 0xFA]);
        let ch_len = usize::from(stream.read_u16().await.unwrap());
        let mut ch_buf = vec![0_u8; ch_len * 2];
        stream.read_exact(&mut ch_buf).await.unwrap();
        let rest_len = usize::from(stream.read_u16().await.unwrap());
        let mut rest_buf = vec![0_u8; rest_len];
        stream.read_exact(&mut rest_buf).await.unwrap();

        let text = "§1\x00127\x001.6.4\x00Legacy Server\x003\x0020";
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut out = vec![0xFF];
        out.extend_from_slice(&(units.len() as u16).to_be_bytes());
        for u in units {
            out.extend_from_slice(&u.to_be_bytes());
        }
        stream.write_all(&out).await.unwrap();
        stream.flush().await.unwrap();
    });

    // 2. Bedrock UDP RakNet mock server
    let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let udp_port = udp.local_addr().unwrap().port();
    let udp_srv = tokio::spawn(async move {
        let mut buf = [0_u8; 256];
        let (n, peer) = udp.recv_from(&mut buf).await.unwrap();
        assert!(n >= 25 && buf[0] == 0x01);

        let motd = b"MCPE;Dedicated Server;662;1.20.71;5;10;13253860892328930865;Bedrock level;Survival;1;19132;19133;";
        let mut pong = Vec::with_capacity(35 + motd.len());
        pong.push(0x1C);
        pong.extend_from_slice(&buf[1..9]);
        pong.extend_from_slice(&99_u64.to_be_bytes());
        pong.extend_from_slice(&buf[9..25]);
        pong.extend_from_slice(&(motd.len() as u16).to_be_bytes());
        pong.extend_from_slice(motd);
        udp.send_to(&pong, peer).await.unwrap();
    });

    let client = SlpClient::new();
    let legacy = client
        .ping_java_legacy("127.0.0.1", Some(tcp_port))
        .await
        .unwrap();
    assert_eq!(legacy.protocol_version, Some(127));
    assert_eq!(legacy.server_version, "1.6.4");
    assert_eq!(legacy.motd, "Legacy Server");
    assert_eq!(legacy.online_players, 3);
    assert_eq!(legacy.max_players, 20);

    let bedrock = client
        .ping_bedrock("127.0.0.1", Some(udp_port))
        .await
        .unwrap();
    assert_eq!(bedrock.edition, "MCPE");
    assert_eq!(bedrock.motd_line1, "Dedicated Server");
    assert_eq!(bedrock.protocol_version, 662);
    assert_eq!(bedrock.online_players, 5);
    assert_eq!(bedrock.port_ipv4, Some(19132));

    tcp_srv.await.unwrap();
    udp_srv.await.unwrap();
}

#[tokio::test]
async fn slp_varint_edge_cases_hidden_counts_and_raknet_magic() {
    // 6-byte malformed VarInt must return Err instead of panicking on << 35
    let six_byte = [0x80_u8, 0x80, 0x80, 0x80, 0x80, 0x01];
    assert!(matches!(
        decode_varint(&six_byte),
        Err(Error::MalformedVarInt)
    ));
    let mut cursor = &six_byte[..];
    assert!(matches!(
        read_varint(&mut cursor).await,
        Err(Error::MalformedVarInt)
    ));

    // 5th byte with high bits 0x70 set must also be rejected
    let overflow_5th = [0x80_u8, 0x80, 0x80, 0x80, 0x70];
    assert!(matches!(
        decode_varint(&overflow_5th),
        Err(Error::MalformedVarInt)
    ));

    // Real-world -1 player counts and non-UUID hover sample lines
    let status: JavaStatusResponse = serde_json::from_value(json!({
        "version": { "name": "Paper 1.21", "protocol": 767 },
        "players": {
            "max": -1,
            "online": -1,
            "sample": [
                { "name": "Hover Line", "id": "" },
                { "name": "Steve", "id": "069a79f4-44e9-4726-a5be-fca90e38aaf5" }
            ]
        },
        "description": "Server"
    }))
    .unwrap();
    assert_eq!(status.players.online, -1);
    assert!(status.players.sample[0].parsed_uuid().is_none());
    assert!(status.players.sample[1].parsed_uuid().is_some());

    // RakNet pong with wrong magic must be rejected
    let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let udp_port = udp.local_addr().unwrap().port();
    let bad_srv = tokio::spawn(async move {
        let mut buf = [0_u8; 256];
        let (_, peer) = udp.recv_from(&mut buf).await.unwrap();
        let mut pong = vec![0x1C];
        pong.extend_from_slice(&[0_u8; 16]);
        pong.extend_from_slice(&[0xAA_u8; 16]); // wrong magic
        let motd = b"MCPE;Test;662;1.20.71;0;10";
        pong.extend_from_slice(&(motd.len() as u16).to_be_bytes());
        pong.extend_from_slice(motd);
        udp.send_to(&pong, peer).await.unwrap();
    });
    let err = SlpClient::new()
        .ping_bedrock("127.0.0.1", Some(udp_port))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidResponse(_)));
    bad_srv.await.unwrap();

    // IPv6 loopback test (gracefully skipped if host disables ::1)
    if let Ok(listener) = TcpListener::bind(("::1", 0)).await {
        let port = listener.local_addr().unwrap().port();
        let srv = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let _ = read_packet(&mut stream).await.unwrap();
            let _ = read_packet(&mut stream).await.unwrap();
            let mut resp = Vec::new();
            write_varint_to_vec(0x00, &mut resp);
            write_mc_string(
                &json!({
                    "version": { "name": "1.21", "protocol": 767 },
                    "players": { "max": 10, "online": 0 },
                    "description": "IPv6"
                })
                .to_string(),
                &mut resp,
            );
            write_packet(&mut stream, &resp).await.unwrap();
            let ping = read_packet(&mut stream).await.unwrap();
            write_packet(&mut stream, &ping).await.unwrap();
        });
        let report = SlpClient::new()
            .ping_java("[::1]", Some(port))
            .await
            .unwrap();
        assert_eq!(report.status.description.to_plain_text(), "IPv6");
        srv.await.unwrap();
    }
}
