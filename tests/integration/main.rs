#[cfg(feature = "http")]
mod common;

mod error;
mod facade;
mod uuid;

#[cfg(feature = "blessing")]
mod blessing;
#[cfg(feature = "bmclapi")]
mod bmclapi;
#[cfg(feature = "curseforge")]
mod curseforge;
#[cfg(feature = "http")]
mod http;
#[cfg(feature = "java")]
mod java;
#[cfg(feature = "loaders")]
mod loaders;
#[cfg(feature = "modrinth")]
mod modrinth;
#[cfg(feature = "mojang")]
mod mojang;
#[cfg(feature = "yggdrasil")]
mod yggdrasil;
