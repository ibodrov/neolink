use crate::bc::model::*;
use crate::bc_protocol::{md5_string, Md5Trunc, TcpSource};
use crate::Result;
use futures::{sink::SinkExt, stream::StreamExt};
use std::net::SocketAddr;
use tokio::time::{timeout, Duration};

lazy_static::lazy_static! {
    static ref TCP_WAIT: Duration = Duration::from_secs(4);
}

pub(crate) struct Discovery;

impl Discovery {
    pub(crate) async fn check_tcp(&self, addr: SocketAddr, channel_id: u8) -> Result<()> {
        let username = "admin";
        let password = Some("123456");
        let mut tcp_source =
            timeout(*TCP_WAIT, TcpSource::new(addr, username, password, false)).await??;

        let md5_username = md5_string(username, Md5Trunc::ZeroLast);
        let md5_password = password
            .map(|p| md5_string(p, Md5Trunc::ZeroLast))
            .unwrap_or_else(|| EMPTY_LEGACY_PASSWORD.to_owned());

        tcp_source
            .send(Bc {
                meta: BcMeta {
                    msg_id: MSG_ID_LOGIN,
                    channel_id,
                    msg_num: 0,
                    stream_type: 0,
                    response_code: 0x00,
                    class: 0x6514,
                },
                body: BcBody::LegacyMsg(LegacyMsg::LoginMsg {
                    username: md5_username,
                    password: md5_password,
                }),
            })
            .await?;

        let _bc: Bc = timeout(*TCP_WAIT, tcp_source.next())
            .await?
            .ok_or(crate::bc_protocol::Error::CannotInitCamera)??;
        Ok(())
    }
}
