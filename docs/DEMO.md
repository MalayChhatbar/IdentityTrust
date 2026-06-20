# Demo Guide

## Local Demo

Start the gateway and dashboard:

```powershell
cargo run -p gateway
```

Open:

```text
http://127.0.0.1:8080
```

Generate multi-channel traffic:

```powershell
cargo run -p simulator
```

Expected demo moments:

- Normal events appear as `silent_pass`.
- New device or behavioral changes appear as `soft_challenge`.
- Suspicious account recovery appears as `soft_challenge`.
- Privileged misuse after failed logins appears as `soc_alert`.

## Browser Extension Demo

1. Open Chrome extensions.
2. Enable developer mode.
3. Load unpacked extension from `extension/`.
4. Keep the gateway running on `http://127.0.0.1:8080`.
5. Open `http://127.0.0.1:8080/assets/test-login.html`.
6. Move the mouse, type in the form, and submit it. The extension posts web-channel behavioral features without collecting raw keystrokes.

If you test a `file://` HTML page instead, enable `Allow access to file URLs` for the extension in `chrome://extensions`.

## Deployment Recommendation

Deploy the gateway as a web service. The dashboard is served by the same binary, so the public URL can be used directly as the prototype link.
