# 传输协议

## 传输与版本

- 传输层：TCP，默认端口 `45871`。端口被占用时回退到随机端口，并通过 mDNS 广播实际端口。
- 协议版本：`1`，在握手消息中交换。版本不一致时控制端会直接报错。
- 所有多字节整数使用大端序。
- 默认仅监听 IPv4 `0.0.0.0`；mDNS 只发布 IPv4 地址。

## 分帧

每一帧的格式：

```text
+----------------+--------+----------------------+
| u32 长度 (BE)  | u8 kind| payload (长度 - 1)    |
+----------------+--------+----------------------+
```

- `长度` 包含 `kind` 字节，因此最小值为 1。
- 最大帧长 `32 MiB`（`MAX_FRAME_LEN`）。
- `kind = 1`：JSON 控制消息。
- `kind = 2`：JPEG 视频帧。

握手阶段使用明文 JSON 帧；握手完成后，`kind` 作为 AEAD 的 AAD，payload 为密文。

## 握手

```text
Viewer                                          Host
  |                                               |
  |<------------- server_hello -------------------|
  |   version / device / pubkey / salt / monitors |
  |                                               |
  |-------------- auth -------------------------->|
  |   viewer pubkey + HMAC(PIN, transcript)       |
  |                                               |
  |<------------- auth_ok ------------------------|
  |   HMAC(PIN, transcript)                       |
  |                                               |
  |========== encrypted frames ==================|
```

### 1. `server_hello`（明文）

主机为每个连接生成新的 X25519 临时密钥对和 16 字节随机 salt，发送：

- 协议版本、应用版本、设备名与 ID、操作系统
- 主机临时公钥（base64）
- salt（base64）
- 显示器列表与当前选中的显示器 ID

### 2. `auth`（明文）

控制端生成自己的临时密钥对，计算：

```text
pin_key      = SHA-256("sys2sys-pin-v1" || PIN)
auth_proof   = HMAC-SHA256(pin_key,
                "sys2sys-auth-v1" || "viewer" || 0x00 ||
                salt || host_pub || viewer_pub)
```

发送自己的公钥与 `auth_proof`。

### 3. PIN 校验与限速

主机用相同输入计算期望值并做常量时间比较。失败时：

- 失败计数加一；连续 5 次失败后自动更换 PIN 并清零计数。
- 延迟 250 ms 后发送 `auth_err` 并关闭连接。
- 同一时间只允许一个控制端；额外的 TCP 连接会收到 `error`（主机正忙）。

### 4. `auth_ok`（明文）

主机返回：

```text
auth_ok_proof = HMAC-SHA256(pin_key,
                  "sys2sys-auth-v1" || "host" || 0x00 ||
                  salt || host_pub || viewer_pub)
```

控制端验证该证明，确认主机也知道 PIN，从而抵御同网段中间人冒充主机。

### 5. 会话密钥派生

```text
shared_secret = X25519(host_private, viewer_public)
okm(64 bytes) = HKDF-SHA256(
    ikm  = shared_secret,
    salt = handshake_salt,
    info = "sys2sys-session-v1" || host_pub || viewer_pub
)
host_to_viewer_key = okm[0..32]
viewer_to_host_key = okm[32..64]
```

两个方向使用不同密钥。每个方向维护独立的 64 位单调递增计数器；nonce 为 `4 字节零 || 计数器大端序`（12 字节）。计数器耗尽会直接终止会话。

### 6. AEAD

- 算法：ChaCha20-Poly1305。
- AAD：帧的 `kind` 字节。
- 每个方向独立密钥与计数器，天然防止重放、乱序与反射。
- 任意解密失败都会终止会话，不尝试恢复。

## 控制消息

握手完成后，JSON 消息的结构为：

```json
{ "type": "video_info", "width": 1280, "height": 720, "monitorName": "内置显示器" }
```

| 消息                   | 方向          | 说明                       |
| ---------------------- | ------------- | -------------------------- |
| `server_hello`         | 主机 → 控制端 | 握手第一阶段，明文         |
| `auth`                 | 控制端 → 主机 | PIN 证明，明文             |
| `auth_ok` / `auth_err` | 主机 → 控制端 | 认证结果，明文             |
| `video_info`           | 主机 → 控制端 | 分辨率或显示器变化时发送   |
| `input`                | 控制端 → 主机 | 鼠标/键盘/滚轮事件         |
| `ping` / `pong`        | 双向          | 心跳与 RTT 测量            |
| `clipboard`            | 双向          | 预留，当前未启用           |
| `bye`                  | 双向          | 主动结束会话               |
| `error`                | 双向          | 错误说明（握手阶段可明文） |

## 输入事件

`input` 消息内部使用 `kind` 区分事件类型：

```json
{ "type": "input", "event": { "kind": "mouse_move", "x": 0.42, "y": 0.61 } }
```

| kind              | 字段                                  | 说明                                   |
| ----------------- | ------------------------------------- | -------------------------------------- |
| `mouse_move`      | `x`, `y`                              | 归一化到当前共享显示器的 `0..1`        |
| `mouse_button`    | `button`, `pressed`                   | `0` 左键、`1` 中键、`2` 右键           |
| `wheel`           | `dx`, `dy`                            | 以滚轮“格”为单位，前端从像素累积       |
| `key`             | `code`, `key`, `pressed`, `modifiers` | DOM code/key + 修饰键位掩码            |
| `key_release_all` | —                                     | 断开、失焦或关闭键盘捕获时释放全部按键 |

修饰键位掩码：Shift=1、Ctrl=2、Alt=4、Meta=8。控制端会根据主机系统自动做 Command ↔ Ctrl 映射。

## 心跳与延迟

- 控制端每 2 秒发送 `ping`，nonce 为当前毫秒时间戳。
- 主机回 `pong`，控制端计算 `now - nonce` 作为 RTT 并显示在工具栏。
- 读循环每秒检查一次停止标志；被控端停止共享时会在 1 秒内退出。

## 背压与丢帧

- 视频通过容量为 8 的有界 Tokio channel 发送；队列满时直接丢弃当前帧。
- `video_info` 若因队列满未发送，会在下一帧重试。
- 输入事件走独立消息，不等待视频队列。
- 前端解码队列只保留最新一帧，避免延迟累积。

## 限制与错误处理

- 任何帧长度非法（0 或 > 32 MiB）立即断开。
- JSON 解析失败、AEAD 校验失败、协议版本不一致都会终止会话。
- 未认证连接最多占用 10 秒握手超时。
- 当前没有协议层流量控制或视频自适应码率；画质由用户手动选择。

## 版本演进

- 协议版本目前固定为 `1`。破坏性变更必须提升版本并拒绝不兼容对端。
- 新增消息类型应保持向后兼容：未知消息被忽略。
- 未来计划：WebRTC 视频通道、剪贴板、文件传输、设备身份与 TOFU。
