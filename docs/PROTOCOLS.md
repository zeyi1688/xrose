# 协议支持

Xrose 使用同一份配置同时适配 **sing-box** 与 **Xray** 两种内核。所选内核不支持某项协议或参数时，Xrose 会跳过对应节点或字段，并在界面中给出提示；仅在配置完全无法使用时才阻止启动。

## 内核版本

| 内核 | 支持版本 | 说明 |
| --- | --- | --- |
| sing-box | 1.12+ | 推荐使用；完整包内置。部分协议需 1.14+（见下表） |
| Xray | 1.8+ | TUN 模式需 26.6.27+；Hysteria2 需 26.x+ |

## 代理协议

| 协议 | sing-box | Xray | 备注 |
| --- | :---: | :---: | --- |
| VLESS | ✓ | ✓ | 支持 XTLS Vision、Reality；VLESS Encryption 仅 Xray |
| VMess | ✓ | ✓ | |
| Trojan | ✓ | ✓ | |
| Shadowsocks | ✓ | ✓ | |
| SOCKS / HTTP | ✓ | ✓ | |
| Hysteria2 | ✓ | ✓（26.x+） | 支持端口跳跃与上下行速率 |
| TUIC | ✓ | — | |
| AnyTLS | ✓ | — | |
| ShadowTLS v3 | ✓ | — | |
| NaiveProxy | ✓ | — | |
| SSH | ✓ | — | |
| Tor | ✓ | — | |

## VPN 协议

| 协议 | sing-box | Xray | 备注 |
| --- | :---: | :---: | --- |
| WireGuard | ✓ | ✓ | 单对端；不创建系统 WireGuard 网卡 |
| OpenVPN | ✓（1.14+） | — | 支持导入 `.ovpn`、账号密码、证书与网页登录 |
| OpenConnect | ✓（1.14+） | — | |

## 传输与加密

| 能力 | sing-box | Xray |
| --- | :---: | :---: |
| WebSocket / gRPC / HTTP/2 | ✓ | ✓ |
| HTTPUpgrade | ✓ | ✓ |
| XHTTP / mKCP / Finalmask | — | ✓ |
| TLS 分片 / ECH | ✓ | — |
| 多路复用（Mux） | ✓ | ✓ |

## 代理链

支持将多个节点串联为代理链。第一跳可以是单个节点、出站组或组网出口，后续跳点为单个节点。使用 UDP 的节点（如 TUIC、Hysteria2）要求前一跳能够转发 UDP。

## 导入格式

- 订阅：Base64、分享链接、Clash / Mihomo YAML、SIP008
- 配置文件：sing-box JSON、Xray JSON、OpenVPN（`.ovpn`）、Xrose 备份
- 规则：SwitchyOmega / AutoProxy
- 二维码：图片拖放或屏幕框选扫描（`Ctrl+Shift+S` / `⇧⌘S`）

内核能力映射的实现细节见 [架构文档](ARCHITECTURE.md#3-xray-与-sing-box-能力映射)。
