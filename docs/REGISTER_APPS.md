# App registration (one time, then users need one click)

RustyFM shows cloud storage in two ways:

1. **System accounts** — already mounted by GNOME/KDE Online Accounts, GVfs or rclone.
   Zero setup for the user.
2. **One-click sign in** — the app runs OAuth itself (PKCE); the token stays on that
   machine.

For the one-click flow, **you (the developer) register the app once**, put the client
ID in `~/.config/rustyfm/oauth.json` (or bake it into `src/oauth.rs`). After that every
user just clicks **Sign in** → browser → Allow → done.

Redirect URI for all three providers:

```
http://127.0.0.1:53682/callback
```

---

## 1. OneDrive (Microsoft Entra / Azure)

1. Open <https://portal.azure.com> → **Microsoft Entra ID** → **App registrations** → **New registration**
2. Name: `RustyFM`
3. Supported account types: **Personal Microsoft accounts** (or "Accounts in any
   organizational directory and personal Microsoft accounts")
4. **Redirect URI**: platform **Mobile and desktop applications** →
   `http://127.0.0.1:53682/callback`
5. **Register**, then copy **Application (client) ID** from **Overview**
6. **API permissions** → **Add a permission** → **Microsoft Graph** → **Delegated**:
   - `Files.ReadWrite.All`
   - `offline_access`
   - `User.Read`
7. No client secret needed (public client + PKCE)
8. Save the ID:

```bash
mkdir -p ~/.config/rustyfm
cat > ~/.config/rustyfm/oauth.json <<'JSON'
{"microsoft": {"client_id": "YOUR-CLIENT-ID", "client_secret": ""}}
JSON
chmod 600 ~/.config/rustyfm/oauth.json
```

## 2. Google Drive (Google Cloud Console)

1. Open <https://console.cloud.google.com> → create (or pick) a project
2. **APIs & Services → Library** → *Google Drive API* → **Enable**
3. **APIs & Services → OAuth consent screen** → **External** → app name, support
   email, developer email → Save. Keep status **Testing** for private use, **Publish**
   for public release
4. **Credentials → Create credentials → OAuth client ID**
   - Application type: **Desktop app**
   - Name: `RustyFM`
   - Copy **Client ID** and **Client secret**
5. Add to the config file:

```json
{"google": {"client_id": "….apps.googleusercontent.com", "client_secret": "…"}}
```

## 3. Dropbox

1. Open <https://www.dropbox.com/developers/apps> → **Create app**
2. API: **Scoped access**; access type: **Full Dropbox** (or *App folder* for less access)
3. Name: `RustyFM` → **Create app**
4. **Permissions** tab: tick `files.content.read`, `files.content.write`,
   `account_info.read` → **Submit**
5. **Settings** tab: copy **App key** and **App secret**
6. Add `http://127.0.0.1:53682/callback` under **Redirect URIs** → **Add**
7. Add to the config file:

```json
{"dropbox": {"client_id": "APP-KEY", "client_secret": "APP-SECRET"}}
```

---

## Baking the client ID into the app (best UX)

`src/oauth.rs` reads the client ID from `oauth.json` first, then from env vars
(`RUSTYFM_MICROSOFT_CLIENT_ID`, …). For a release build you can hardcode the public
client IDs:

```rust
// src/oauth.rs
const BAKED: [(&str, &str); 3] = [
    ("microsoft", "YOUR-MS-CLIENT-ID"),
    ("google",    "YOUR-GOOGLE-CLIENT-ID.apps.googleusercontent.com"),
    ("dropbox",   "YOUR-DROPBOX-APP-KEY"),
];
```

Never commit client secrets. Google's desktop client secret is not really secret, but
keep it out of the repo anyway — let users supply their own `oauth.json`.

## Where the token goes

```
~/.config/rustyfm/tokens.json   (mode 0600)
```

Only the refresh token, only on that machine. No server, no telemetry. Logout:
`oauth::logout(key)` removes the entry.

## Mounting

After sign-in the app writes the token into rclone (`rclone config create`), so the
**Mount** button works exactly like the rclone path:

```
rclone mount onedrive: ~/Cloud/onedrive --vfs-cache-mode writes --daemon
```

## Release checklist

- [ ] All three apps registered, redirect URI `http://127.0.0.1:53682/callback`
- [ ] Client IDs in `oauth.json` or baked into `src/oauth.rs`
- [ ] `rclone` in `Recommends:` of the package
- [ ] Token file mode 0600 (the code sets it)
- [ ] Logout tested
- [ ] Google consent screen published (otherwise only test users can sign in)
