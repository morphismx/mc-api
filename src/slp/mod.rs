//! Minecraft Server List Ping (SLP) client (zero HTTP dependencies):
//! - Native Java Edition 1.7+ TCP VarInt status & ping
//! - Native Java Edition 1.4–1.6 legacy `FE 01 FA` ping
//! - Native Bedrock Edition UDP RakNet Unconnected Ping
//! - Optional `_minecraft._tcp` DNS SRV resolution (`slp-srv` feature)

pub mod models;
pub mod srv;
pub mod varint;

pub use models::{
    BedrockStatus, ChatComponent, JavaPingReport, JavaPlayerSample, JavaPlayersInfo,
    JavaStatusResponse, JavaVersionInfo, LegacyJavaStatus,
};
pub use srv::ResolvedTarget;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

use crate::error::{Error, Result};
use srv::normalize_host_literal;
#[cfg(not(feature = "slp-srv"))]
use srv::resolve_java_target;
#[cfg(feature = "slp-srv")]
use srv::{SrvResolverCache, resolve_java_target_with_cache};
use varint::{decode_varint, read_packet, write_mc_string, write_packet, write_varint_to_vec};

const DEFAULT_PROTOCOL_VERSION: i32 = 767;
const RAKNET_OFFLINE_MAGIC: [u8; 16] = [
    0x00, 0xFF, 0xFF, 0x00, 0xFE, 0xFE, 0xFE, 0xFE, 0xFD, 0xFD, 0xFD, 0xFD, 0x12, 0x34, 0x56, 0x78,
];
/// `FE 01 FA` + UTF-16BE length (11) + `"MC|PingHost"` in UTF-16BE.
const LEGACY_PING_HEADER: [u8; 27] = [
    0xFE, 0x01, 0xFA, 0x00, 0x0B, 0x00, b'M', 0x00, b'C', 0x00, b'|', 0x00, b'P', 0x00, b'i', 0x00,
    b'n', 0x00, b'g', 0x00, b'H', 0x00, b'o', 0x00, b's', 0x00, b't',
];

/// Async client for native Minecraft Server List Ping (Java Modern, Java Legacy, and Bedrock RakNet).
#[derive(Clone, Debug)]
pub struct SlpClient {
    timeout: Duration,
    resolve_srv: bool,
    protocol_version: i32,
    #[cfg(feature = "slp-srv")]
    srv_cache: SrvResolverCache,
}

/// Builder for [`SlpClient`].
#[derive(Clone, Debug)]
pub struct SlpClientBuilder {
    timeout: Duration,
    resolve_srv: bool,
    protocol_version: i32,
}

impl Default for SlpClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl SlpClientBuilder {
    /// Creates a new builder with a 5-second timeout and SRV resolution enabled.
    pub fn new() -> Self {
        Self {
            timeout: Duration::from_secs(5),
            resolve_srv: true,
            protocol_version: DEFAULT_PROTOCOL_VERSION,
        }
    }

    /// Sets the network connect/read/write timeout.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Enables or disables `_minecraft._tcp` DNS SRV resolution when port is omitted.
    pub fn resolve_srv(mut self, resolve_srv: bool) -> Self {
        self.resolve_srv = resolve_srv;
        self
    }

    /// Sets the protocol version advertised in the Java 1.7+ Handshake packet.
    pub fn protocol_version(mut self, protocol_version: i32) -> Self {
        self.protocol_version = protocol_version;
        self
    }

    /// Builds the [`SlpClient`].
    pub fn build(self) -> SlpClient {
        SlpClient {
            timeout: self.timeout,
            resolve_srv: self.resolve_srv,
            protocol_version: self.protocol_version,
            #[cfg(feature = "slp-srv")]
            srv_cache: SrvResolverCache::default(),
        }
    }
}

impl Default for SlpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl SlpClient {
    /// Creates a [`SlpClient`] with default settings.
    pub fn new() -> Self {
        SlpClientBuilder::new().build()
    }

    /// Returns a [`SlpClientBuilder`].
    pub fn builder() -> SlpClientBuilder {
        SlpClientBuilder::new()
    }

    /// Pings a Minecraft Java Edition 1.7+ server using the Netty VarInt SLP protocol
    /// (<https://minecraft.wiki/w/Java_Edition_protocol/Server_List_Ping>).
    pub async fn ping_java(&self, host: &str, port: Option<u16>) -> Result<JavaPingReport> {
        let fut = async {
            #[cfg(feature = "slp-srv")]
            let target =
                resolve_java_target_with_cache(host, port, self.resolve_srv, Some(&self.srv_cache))
                    .await;
            #[cfg(not(feature = "slp-srv"))]
            let target = resolve_java_target(host, port, self.resolve_srv).await;
            let mut stream = TcpStream::connect((target.host.as_str(), target.port)).await?;

            // 1. Handshake (Packet ID 0x00, Next State = 1 for Status)
            let mut handshake = Vec::new();
            write_varint_to_vec(0x00, &mut handshake);
            write_varint_to_vec(self.protocol_version, &mut handshake);
            write_mc_string(&target.host, &mut handshake);
            handshake.extend_from_slice(&target.port.to_be_bytes());
            write_varint_to_vec(1, &mut handshake);
            write_packet(&mut stream, &handshake).await?;

            // 2. Status Request (Packet ID 0x00, empty body)
            write_packet(&mut stream, &[0x00]).await?;

            // 3. Status Response (Packet ID 0x00 + VarInt JSON string)
            let status_frame = read_packet(&mut stream).await?;
            let (pkt_id, offset) = decode_varint(&status_frame)?;
            if pkt_id != 0x00 {
                return Err(Error::UnexpectedPacketId(pkt_id));
            }
            let (json_len, str_offset) = decode_varint(&status_frame[offset..])?;
            if json_len < 0 {
                return Err(Error::MalformedVarInt);
            }
            let start = offset + str_offset;
            let end = start
                .checked_add(json_len as usize)
                .ok_or(Error::MalformedVarInt)?;
            if end > status_frame.len() {
                return Err(Error::InvalidResponse(
                    "status JSON truncated inside frame".to_string(),
                ));
            }
            let status: JavaStatusResponse = serde_json::from_slice(&status_frame[start..end])?;

            // 4. Ping Request (Packet ID 0x01 + i64 timestamp) -> Pong Response
            let ping_token = now_millis_i64();
            let mut ping_pkt = Vec::with_capacity(9);
            write_varint_to_vec(0x01, &mut ping_pkt);
            ping_pkt.extend_from_slice(&ping_token.to_be_bytes());

            let started = Instant::now();
            write_packet(&mut stream, &ping_pkt).await?;
            let pong_frame = read_packet(&mut stream).await?;
            let latency = started.elapsed();

            let (pong_id, pong_off) = decode_varint(&pong_frame)?;
            if pong_id != 0x01 {
                return Err(Error::UnexpectedPacketId(pong_id));
            }
            if pong_frame.len() < pong_off + 8 {
                return Err(Error::InvalidResponse("truncated pong payload".into()));
            }

            Ok(JavaPingReport {
                target,
                status,
                latency,
            })
        };

        tokio::time::timeout(self.timeout, fut)
            .await
            .map_err(|_| Error::Timeout)?
    }

    /// Pings a Minecraft Java Edition 1.4–1.6 server using the legacy `FE 01 FA` protocol
    /// (<https://minecraft.wiki/w/Java_Edition_protocol/Server_List_Ping#1.6>).
    pub async fn ping_java_legacy(
        &self,
        host: &str,
        port: Option<u16>,
    ) -> Result<LegacyJavaStatus> {
        let clean_host = normalize_host_literal(host);
        let port = port.unwrap_or(25565);

        let fut = async {
            let started = Instant::now();
            let mut stream = TcpStream::connect((clean_host, port)).await?;

            let host_u16_len = clean_host.encode_utf16().count();
            if host_u16_len > 32_760 {
                return Err(Error::InvalidResponse(
                    "legacy ping hostname too long".into(),
                ));
            }
            let rest_len = (7 + host_u16_len * 2) as u16;

            let mut pkt = Vec::with_capacity(LEGACY_PING_HEADER.len() + 9 + host_u16_len * 2);
            pkt.extend_from_slice(&LEGACY_PING_HEADER);
            pkt.extend_from_slice(&rest_len.to_be_bytes());
            pkt.push(74); // 1.6.4 protocol version
            pkt.extend_from_slice(&(host_u16_len as u16).to_be_bytes());
            for ch in clean_host.encode_utf16() {
                pkt.extend_from_slice(&ch.to_be_bytes());
            }
            pkt.extend_from_slice(&i32::from(port).to_be_bytes());

            stream.write_all(&pkt).await?;
            stream.flush().await?;

            let packet_id = stream.read_u8().await?;
            if packet_id != 0xFF {
                return Err(Error::UnexpectedPacketId(i32::from(packet_id)));
            }
            let char_count = usize::from(stream.read_u16().await?);
            let mut raw_bytes = vec![0_u8; char_count * 2];
            stream.read_exact(&mut raw_bytes).await?;
            let latency = started.elapsed();

            let u16_units: Vec<u16> = raw_bytes
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            let text = String::from_utf16_lossy(&u16_units);
            parse_legacy_response(&text, latency)
        };

        tokio::time::timeout(self.timeout, fut)
            .await
            .map_err(|_| Error::Timeout)?
    }

    /// Pings a Minecraft Bedrock Edition server via UDP RakNet Unconnected Ping (`0x01` / `0x1C`)
    /// (<https://minecraft.wiki/w/RakNet#Unconnected_Ping>).
    pub async fn ping_bedrock(&self, host: &str, port: Option<u16>) -> Result<BedrockStatus> {
        let clean_host = normalize_host_literal(host);
        let port = port.unwrap_or(19132);

        let fut = async {
            let remote_addr = tokio::net::lookup_host((clean_host, port))
                .await?
                .next()
                .ok_or_else(|| {
                    Error::InvalidResponse("failed to resolve Bedrock server address".into())
                })?;
            let bind_addr = if remote_addr.is_ipv6() {
                "[::]:0"
            } else {
                "0.0.0.0:0"
            };
            let socket = UdpSocket::bind(bind_addr).await?;
            socket.connect(remote_addr).await?;

            let mut ping = Vec::with_capacity(33);
            ping.push(0x01); // Unconnected Ping
            ping.extend_from_slice(&now_millis_i64().to_be_bytes());
            ping.extend_from_slice(&RAKNET_OFFLINE_MAGIC);
            ping.extend_from_slice(&2_u64.to_be_bytes()); // Client GUID

            let started = Instant::now();
            socket.send(&ping).await?;

            let mut buf = [0_u8; 4096];
            let n = socket.recv(&mut buf).await?;
            let latency = started.elapsed();

            if n < 35 || buf[0] != 0x1C || buf[17..33] != RAKNET_OFFLINE_MAGIC {
                return Err(Error::InvalidResponse(
                    "invalid RakNet Unconnected Pong packet".to_string(),
                ));
            }
            let str_len = usize::from(u16::from_be_bytes([buf[33], buf[34]]));
            if 35 + str_len > n {
                return Err(Error::InvalidResponse(
                    "truncated RakNet MOTD payload".to_string(),
                ));
            }
            let motd_raw = String::from_utf8_lossy(&buf[35..35 + str_len]);
            parse_bedrock_motd(&motd_raw, latency)
        };

        tokio::time::timeout(self.timeout, fut)
            .await
            .map_err(|_| Error::Timeout)?
    }
}

fn parse_legacy_response(text: &str, latency: Duration) -> Result<LegacyJavaStatus> {
    if let Some(rest) = text.strip_prefix("§1\0") {
        let parts: Vec<&str> = rest.split('\0').collect();
        if parts.len() >= 5 {
            return Ok(LegacyJavaStatus {
                protocol_version: parts[0].parse().ok(),
                server_version: parts[1].to_string(),
                motd: parts[2].to_string(),
                online_players: parts[3].parse().unwrap_or(0),
                max_players: parts[4].parse().unwrap_or(0),
                latency,
            });
        }
    }

    let parts: Vec<&str> = text.split('§').collect();
    if parts.len() >= 3 {
        let max_players = parts[parts.len() - 1]
            .parse()
            .map_err(|_| Error::InvalidResponse("invalid legacy max_players".into()))?;
        let online_players = parts[parts.len() - 2]
            .parse()
            .map_err(|_| Error::InvalidResponse("invalid legacy online_players".into()))?;
        let motd = parts[..parts.len() - 2].join("§");
        return Ok(LegacyJavaStatus {
            protocol_version: None,
            server_version: String::new(),
            motd,
            online_players,
            max_players,
            latency,
        });
    }

    Err(Error::InvalidResponse(format!(
        "unrecognized legacy ping response: {text}"
    )))
}

fn non_empty_field(fields: &[&str], idx: usize) -> Option<String> {
    fields
        .get(idx)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn parse_bedrock_motd(raw: &str, latency: Duration) -> Result<BedrockStatus> {
    let fields: Vec<&str> = raw.split(';').collect();
    if fields.len() < 6 {
        return Err(Error::InvalidResponse(format!(
            "expected >=6 semicolon fields in RakNet pong, got {}",
            fields.len()
        )));
    }
    Ok(BedrockStatus {
        edition: fields[0].to_string(),
        motd_line1: fields[1].to_string(),
        protocol_version: fields[2].parse().unwrap_or(0),
        version_name: fields[3].to_string(),
        online_players: fields[4].parse().unwrap_or(0),
        max_players: fields[5].parse().unwrap_or(0),
        server_id: non_empty_field(&fields, 6),
        motd_line2: non_empty_field(&fields, 7),
        game_mode: non_empty_field(&fields, 8),
        port_ipv4: fields.get(10).and_then(|s| s.parse().ok()),
        port_ipv6: fields.get(11).and_then(|s| s.parse().ok()),
        latency,
    })
}

fn now_millis_i64() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
