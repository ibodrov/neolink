use serde::{Deserialize, Serialize};
use std::{
    io::Error,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6, ToSocketAddrs},
};

/// Discovery methods (TCP-only, retained for API compatibility)
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiscoveryMethods {
    /// No UDP discovery
    #[serde(alias = "none", alias = "local", alias = "remote", alias = "map", alias = "relay", alias = "cellular", alias = "debug")]
    None,
}

/// Result of address resolution
pub enum SocketAddrOrUid {
    /// A resolved socket address
    SocketAddr(SocketAddr),
}

/// An extension of ToSocketAddrs that resolves to socket addresses
pub trait ToSocketAddrsOrUid: ToSocketAddrs {
    /// The return type of the function
    type UidIter: Iterator<Item = SocketAddrOrUid>;

    /// Resolve to socket addresses
    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error>;
}

impl ToSocketAddrsOrUid for SocketAddr {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for str {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for String {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for (&str, u16) {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for (IpAddr, u16) {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for (String, u16) {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for (Ipv4Addr, u16) {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for (Ipv6Addr, u16) {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for SocketAddrV4 {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for SocketAddrV6 {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl ToSocketAddrsOrUid for &'_ [SocketAddr] {
    type UidIter = std::vec::IntoIter<SocketAddrOrUid>;

    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        Ok(self
            .to_socket_addrs()?
            .map(SocketAddrOrUid::SocketAddr)
            .collect::<Vec<_>>()
            .into_iter())
    }
}

impl<T: ToSocketAddrsOrUid + ?Sized> ToSocketAddrsOrUid for &T {
    type UidIter = T::UidIter;
    fn to_socket_addrs_or_uid(&self) -> Result<Self::UidIter, Error> {
        (**self).to_socket_addrs_or_uid()
    }
}
