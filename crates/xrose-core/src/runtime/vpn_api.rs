//! Typed, authenticated gRPC client for sing-box 1.14+ OpenVPN runtime status
//! and interactive / SSO authentication challenges.

use std::collections::BTreeMap;
use std::time::Duration;

use prost::Message;
use serde::{Deserialize, Serialize};
use tonic::{Request, client::Grpc, transport::Channel};
use tonic_prost::ProstCodec;

use crate::{Error, Result};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VpnEndpointState {
    #[default]
    Connecting,
    AuthPending,
    Connected,
    Error,
}

impl VpnEndpointState {
    fn from_wire(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auth-pending" | "auth_pending" => Self::AuthPending,
            "connected" => Self::Connected,
            "error" => Self::Error,
            _ => Self::Connecting,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VpnChallengeKind {
    OpenUrl,
    Credentials,
    Secret,
    #[default]
    Message,
}

impl VpnChallengeKind {
    fn from_wire(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "open-url" | "open_url" => Some(Self::OpenUrl),
            "credentials" => Some(Self::Credentials),
            "secret" => Some(Self::Secret),
            "message" => Some(Self::Message),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VpnChallenge {
    pub id: String,
    pub kind: VpnChallengeKind,
    pub username: String,
    pub message: String,
    pub url: String,
    pub secret_message: String,
    pub echo: bool,
    pub previous_error: String,
    /// Unix timestamp in seconds when the pending challenge expires, if provided.
    pub deadline: Option<i64>,
}

impl VpnChallenge {
    fn from_proto(proto: OpenVpnChallengeProto) -> Option<Self> {
        let kind = VpnChallengeKind::from_wire(&proto.kind)?;
        let id = proto.id.trim().to_string();
        if id.is_empty() {
            return None;
        }
        let url = validate_challenge_url(&proto.url);
        if kind == VpnChallengeKind::OpenUrl && url.is_empty() {
            return None;
        }
        Some(Self {
            id,
            kind,
            username: proto.username,
            message: proto.message,
            url,
            secret_message: proto.secret_message,
            echo: proto.echo,
            previous_error: proto.previous_error,
            deadline: (proto.deadline > 0).then_some(proto.deadline),
        })
    }

    pub fn masked_for_privacy(&self) -> Self {
        let mut masked = self.clone();
        if !masked.username.is_empty() {
            masked.username = "***".into();
        }
        masked
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VpnTunnelInfo {
    pub server: String,
    pub network: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub dns: Vec<String>,
    pub mtu: u32,
    pub connected_since: Option<i64>,
    pub cipher: String,
}

impl VpnTunnelInfo {
    fn from_proto(proto: OpenVpnTunnelInfoProto) -> Self {
        Self {
            server: proto.server,
            network: proto.network,
            ipv4: proto.ipv4,
            ipv6: proto.ipv6,
            dns: proto.dns,
            mtu: proto.mtu,
            connected_since: (proto.connected_since > 0).then_some(proto.connected_since),
            cipher: proto.cipher,
        }
    }

    pub fn masked_for_privacy(&self) -> Self {
        let mut masked = self.clone();
        if !masked.server.is_empty() {
            masked.server = "•••".into();
        }
        if !masked.ipv4.is_empty() {
            masked.ipv4 = vec!["•••".into()];
        }
        if !masked.ipv6.is_empty() {
            masked.ipv6 = vec!["•••".into()];
        }
        if !masked.dns.is_empty() {
            masked.dns = vec!["•••".into()];
        }
        masked
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VpnEndpointRuntime {
    pub endpoint_tag: String,
    pub node_id: String,
    pub state: VpnEndpointState,
    pub state_text: String,
    pub challenge: Option<VpnChallenge>,
    pub error: String,
    pub tunnel: Option<VpnTunnelInfo>,
    pub updated_at: i64,
}

impl VpnEndpointRuntime {
    pub fn masked_for_privacy(&self) -> Self {
        let mut masked = self.clone();
        masked.challenge = masked
            .challenge
            .as_ref()
            .map(VpnChallenge::masked_for_privacy);
        masked.tunnel = masked
            .tunnel
            .as_ref()
            .map(VpnTunnelInfo::masked_for_privacy);
        masked
    }
}

/// Only allow http/https URLs with a valid host to be opened in the OS browser.
pub fn validate_challenge_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return String::new();
    }
    match url::Url::parse(trimmed) {
        Ok(parsed)
            if matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some() =>
        {
            trimmed.to_string()
        }
        _ => String::new(),
    }
}

pub(crate) fn node_id_for_endpoint_tag(endpoint_tag: &str) -> String {
    endpoint_tag
        .strip_prefix("node-")
        .unwrap_or(endpoint_tag)
        .to_string()
}

pub(crate) fn convert_status_update(
    update: OpenVpnStatusUpdateProto,
    now: i64,
) -> BTreeMap<String, VpnEndpointRuntime> {
    let mut result = BTreeMap::new();
    for ep in update.endpoints {
        let endpoint_tag = ep.endpoint_tag.trim().to_string();
        if endpoint_tag.is_empty() {
            continue;
        }
        let node_id = node_id_for_endpoint_tag(&endpoint_tag);
        let challenge = ep.challenge.and_then(VpnChallenge::from_proto);
        let mut state = VpnEndpointState::from_wire(&ep.state);
        if challenge.is_some() && state == VpnEndpointState::Connecting {
            state = VpnEndpointState::AuthPending;
        }
        let runtime = VpnEndpointRuntime {
            endpoint_tag,
            node_id: node_id.clone(),
            state,
            state_text: ep.state_text,
            challenge,
            error: ep.error,
            tunnel: ep.tunnel_info.map(VpnTunnelInfo::from_proto),
            updated_at: now,
        };
        result.insert(node_id, runtime);
    }
    result
}

// Wire field numbers are pinned to sing-box v1.14 daemon/started_service.proto.
// Unknown fields are ignored by prost for forward-compatible reads.
#[derive(Clone, PartialEq, Message)]
struct Empty {}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct OpenVpnStatusUpdateProto {
    #[prost(message, repeated, tag = "1")]
    pub endpoints: Vec<OpenVpnEndpointStatusProto>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct OpenVpnEndpointStatusProto {
    #[prost(string, tag = "1")]
    pub endpoint_tag: String,
    #[prost(string, tag = "2")]
    pub state: String,
    #[prost(string, tag = "3")]
    pub state_text: String,
    #[prost(message, optional, tag = "4")]
    pub challenge: Option<OpenVpnChallengeProto>,
    #[prost(string, tag = "5")]
    pub error: String,
    #[prost(message, optional, tag = "6")]
    pub tunnel_info: Option<OpenVpnTunnelInfoProto>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct OpenVpnTunnelInfoProto {
    #[prost(string, tag = "1")]
    pub server: String,
    #[prost(string, tag = "3")]
    pub network: String,
    #[prost(string, repeated, tag = "4")]
    pub ipv4: Vec<String>,
    #[prost(string, repeated, tag = "5")]
    pub ipv6: Vec<String>,
    #[prost(string, repeated, tag = "6")]
    pub dns: Vec<String>,
    #[prost(uint32, tag = "7")]
    pub mtu: u32,
    #[prost(int64, tag = "8")]
    pub connected_since: i64,
    #[prost(string, tag = "9")]
    pub cipher: String,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct OpenVpnChallengeProto {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(string, tag = "2")]
    pub kind: String,
    #[prost(string, tag = "3")]
    pub username: String,
    #[prost(string, tag = "4")]
    pub message: String,
    #[prost(string, tag = "5")]
    pub url: String,
    #[prost(string, tag = "6")]
    pub secret_message: String,
    #[prost(bool, tag = "7")]
    pub echo: bool,
    #[prost(string, tag = "8")]
    pub previous_error: String,
    #[prost(int64, tag = "9")]
    pub deadline: i64,
}

#[derive(Clone, PartialEq, Message)]
struct OpenVpnChallengeSubmissionProto {
    #[prost(string, tag = "1")]
    endpoint_tag: String,
    #[prost(string, tag = "2")]
    challenge_id: String,
    #[prost(string, tag = "3")]
    username: String,
    #[prost(string, tag = "4")]
    password: String,
    #[prost(string, tag = "5")]
    secret: String,
}

#[derive(Clone, PartialEq, Message)]
struct OpenVpnChallengeCancelProto {
    #[prost(string, tag = "1")]
    endpoint_tag: String,
    #[prost(string, tag = "2")]
    challenge_id: String,
}

#[derive(Clone)]
pub(crate) struct VpnApiClient {
    channel: Channel,
    secret: String,
}

impl VpnApiClient {
    pub(crate) async fn connect(port: u16, secret: String) -> Result<Self> {
        let endpoint = Channel::from_shared(format!("http://127.0.0.1:{port}"))
            .map_err(|_| Error::other("VPN 控制 API 地址无效"))?
            .connect_timeout(Duration::from_secs(2));
        let channel = endpoint
            .connect()
            .await
            .map_err(|_| Error::other("VPN 控制 API 尚未就绪"))?;
        Ok(Self { channel, secret })
    }

    fn request<T>(&self, message: T) -> Result<Request<T>> {
        let mut req = Request::new(message);
        req.metadata_mut().insert(
            "authorization",
            format!("Bearer {}", self.secret)
                .parse()
                .map_err(|_| Error::other("VPN 控制 API 凭证无效"))?,
        );
        Ok(req)
    }

    pub(crate) async fn subscribe_openvpn_status(
        &self,
    ) -> Result<tonic::Streaming<OpenVpnStatusUpdateProto>> {
        let mut grpc = Grpc::new(self.channel.clone());
        grpc.ready()
            .await
            .map_err(|_| Error::other("VPN 控制 API 尚未就绪"))?;
        grpc.server_streaming(
            self.request(Empty {})?,
            tonic::codegen::http::uri::PathAndQuery::from_static(
                "/daemon.StartedService/SubscribeOpenVPNStatus",
            ),
            ProstCodec::default(),
        )
        .await
        .map(|response| response.into_inner())
        .map_err(|status| Error::other(format!("订阅 OpenVPN 状态失败：{}", status.message())))
    }

    pub(crate) async fn submit_openvpn_challenge(
        &self,
        endpoint_tag: String,
        challenge_id: String,
        username: String,
        password: String,
        secret: String,
    ) -> Result<()> {
        let mut grpc = Grpc::new(self.channel.clone());
        grpc.ready()
            .await
            .map_err(|_| Error::other("VPN 控制 API 不可用"))?;
        let _: tonic::Response<Empty> = grpc
            .unary(
                self.request(OpenVpnChallengeSubmissionProto {
                    endpoint_tag,
                    challenge_id,
                    username,
                    password,
                    secret,
                })?,
                tonic::codegen::http::uri::PathAndQuery::from_static(
                    "/daemon.StartedService/SubmitOpenVPNChallengeResponse",
                ),
                ProstCodec::default(),
            )
            .await
            .map_err(|status| {
                Error::other(format!("提交 OpenVPN 认证失败：{}", status.message()))
            })?;
        Ok(())
    }

    pub(crate) async fn cancel_openvpn_challenge(
        &self,
        endpoint_tag: String,
        challenge_id: String,
    ) -> Result<()> {
        let mut grpc = Grpc::new(self.channel.clone());
        grpc.ready()
            .await
            .map_err(|_| Error::other("VPN 控制 API 不可用"))?;
        let _: tonic::Response<Empty> = grpc
            .unary(
                self.request(OpenVpnChallengeCancelProto {
                    endpoint_tag,
                    challenge_id,
                })?,
                tonic::codegen::http::uri::PathAndQuery::from_static(
                    "/daemon.StartedService/CancelOpenVPNChallenge",
                ),
                ProstCodec::default(),
            )
            .await
            .map_err(|status| {
                Error::other(format!("取消 OpenVPN 认证失败：{}", status.message()))
            })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_challenge_url_schemes_strictly() {
        assert_eq!(
            validate_challenge_url("https://sso.vpn.example/login?state=fixture"),
            "https://sso.vpn.example/login?state=fixture"
        );
        assert_eq!(
            validate_challenge_url("http://198.51.100.10:8080/auth"),
            "http://198.51.100.10:8080/auth"
        );
        for bad in [
            "",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "cmd://calc",
            "https://sso.vpn.example/\nnewline",
            "not-a-url",
        ] {
            assert!(
                validate_challenge_url(bad).is_empty(),
                "expected rejection for {bad:?}"
            );
        }
    }

    #[test]
    fn roundtrips_openvpn_status_and_challenge_wire_messages() {
        let update = OpenVpnStatusUpdateProto {
            endpoints: vec![
                OpenVpnEndpointStatusProto {
                    endpoint_tag: "node-vpn-sso".into(),
                    state: "auth-pending".into(),
                    state_text: "waiting for SSO".into(),
                    challenge: Some(OpenVpnChallengeProto {
                        id: "chal-1".into(),
                        kind: "open-url".into(),
                        username: "fixture-user".into(),
                        message: "Complete browser sign-in".into(),
                        url: "https://sso.vpn.example/auth?token=fixture".into(),
                        secret_message: String::new(),
                        echo: false,
                        previous_error: String::new(),
                        deadline: 1_900_000_000,
                    }),
                    error: String::new(),
                    tunnel_info: None,
                },
                OpenVpnEndpointStatusProto {
                    endpoint_tag: "node-vpn-connected".into(),
                    state: "connected".into(),
                    state_text: "connected".into(),
                    challenge: None,
                    error: String::new(),
                    tunnel_info: Some(OpenVpnTunnelInfoProto {
                        server: "203.0.113.10:1194".into(),
                        network: "udp".into(),
                        ipv4: vec!["198.51.100.2/24".into()],
                        ipv6: vec![],
                        dns: vec!["198.51.100.1".into()],
                        mtu: 1500,
                        connected_since: 1_899_999_900,
                        cipher: "AES-256-GCM".into(),
                    }),
                },
            ],
        };
        let encoded = update.encode_to_vec();
        let decoded = OpenVpnStatusUpdateProto::decode(encoded.as_slice()).unwrap();
        assert_eq!(decoded, update);

        let converted = convert_status_update(decoded, 1_899_999_950);
        let sso = converted.get("vpn-sso").unwrap();
        assert_eq!(sso.state, VpnEndpointState::AuthPending);
        assert_eq!(sso.endpoint_tag, "node-vpn-sso");
        let chal = sso.challenge.as_ref().unwrap();
        assert_eq!(chal.kind, VpnChallengeKind::OpenUrl);
        assert_eq!(chal.url, "https://sso.vpn.example/auth?token=fixture");
        assert_eq!(chal.deadline, Some(1_900_000_000));
        assert_eq!(sso.masked_for_privacy().challenge.unwrap().username, "***");

        let conn = converted.get("vpn-connected").unwrap();
        assert_eq!(conn.state, VpnEndpointState::Connected);
        let tunnel = conn.tunnel.as_ref().unwrap();
        assert_eq!(tunnel.network, "udp");
        assert_eq!(tunnel.cipher, "AES-256-GCM");
        assert_eq!(tunnel.mtu, 1500);
        let masked_tunnel = conn.masked_for_privacy().tunnel.unwrap();
        assert_eq!(masked_tunnel.server, "•••");
        assert_eq!(masked_tunnel.ipv4, vec!["•••".to_string()]);
    }

    #[test]
    fn drops_open_url_challenge_with_invalid_scheme() {
        let update = OpenVpnStatusUpdateProto {
            endpoints: vec![OpenVpnEndpointStatusProto {
                endpoint_tag: "node-vpn-bad".into(),
                state: "auth-pending".into(),
                state_text: String::new(),
                challenge: Some(OpenVpnChallengeProto {
                    id: "chal-bad".into(),
                    kind: "open-url".into(),
                    username: String::new(),
                    message: String::new(),
                    url: "file:///C:/Windows/System32/calc.exe".into(),
                    secret_message: String::new(),
                    echo: false,
                    previous_error: String::new(),
                    deadline: 0,
                }),
                error: String::new(),
                tunnel_info: None,
            }],
        };
        let converted = convert_status_update(update, 1_900_000_000);
        assert!(converted.get("vpn-bad").unwrap().challenge.is_none());
    }

    #[test]
    fn roundtrips_submission_and_cancel_messages() {
        let submit = OpenVpnChallengeSubmissionProto {
            endpoint_tag: "node-vpn-1".into(),
            challenge_id: "chal-1".into(),
            username: "fixture-user".into(),
            password: "fixture-password".into(),
            secret: "123456".into(),
        };
        let decoded_submit =
            OpenVpnChallengeSubmissionProto::decode(submit.encode_to_vec().as_slice()).unwrap();
        assert_eq!(decoded_submit, submit);

        let cancel = OpenVpnChallengeCancelProto {
            endpoint_tag: "node-vpn-1".into(),
            challenge_id: "chal-1".into(),
        };
        let decoded_cancel =
            OpenVpnChallengeCancelProto::decode(cancel.encode_to_vec().as_slice()).unwrap();
        assert_eq!(decoded_cancel, cancel);
    }
}
