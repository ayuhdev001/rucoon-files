# App registration — ek baar karna hai, phir user ke liye 1 click

RustyFM do tarah se cloud dikhata hai:

1. **System accounts** — jo pehle se mounted hain (GNOME/KDE Online Accounts, GVfs, rclone mount). User ke liye zero setup.
2. **One-click sign in** — app khud OAuth karta hai (PKCE), token sirf us machine pe rehta hai.

One-click ke liye **tum (developer) ek baar** app register karte ho, client ID code me
ya `~/.config/rustyfm/oauth.json` me daalte ho. Uske baad har user sirf
"Sign in · OneDrive" dabata hai → browser → Allow → done.

Redirect URI (teeno me same):

```
http://127.0.0.1:53682/callback
```

---

## 1. OneDrive (Microsoft Entra / Azure)

1. <https://portal.azure.com> → **Microsoft Entra ID** → **App registrations** → **New registration**
2. Name: `RustyFM`
3. Supported account types: **Personal Microsoft accounts only** (ya "Accounts in any organizational directory and personal Microsoft accounts")
4. **Redirect URI**: platform **Mobile and desktop applications** → `http://127.0.0.1:53682/callback`
5. **Register** → **Overview** se **Application (client) ID** copy karo
6. **API permissions** → **Add a permission** → **Microsoft Graph** → **Delegated permissions**:
   - `Files.ReadWrite.All`
   - `offline_access`
   - `User.Read`
   → **Grant admin consent** (personal account me zarurat nahi)
7. Client secret **nahi** chahiye (public client + PKCE)
8. Client ID daalo:
   ```bash
   mkdir -p ~/.config/rustyfm
   cat > ~/.config/rustyfm/oauth.json <<'EOF'
   {"microsoft": {"client_id": "YOUR-CLIENT-ID", "client_secret": ""}}
   EOF
   chmod 600 ~/.config/rustyfm/oauth.json
   ```

## 2. Google Drive (Google Cloud Console)

1. <https://console.cloud.google.com> → naya project banao (ya existing)
2. **APIs & Services → Library** → *Google Drive API* → **Enable**
3. **APIs & Services → OAuth consent screen** → **External** → app name, support email, developer email → Save
   - Publishing status **Testing** rakho to sirf tumhare test users login karenge; public ke liye **Publish**
4. **Credentials → Create credentials → OAuth client ID**
   - Application type: **Desktop app**
   - Name: `RustyFM`
   - **Create** → **Client ID** aur **Client secret** copy karo
5. Redirect URI add karne ki zarurat nahi (desktop app loopback allow karta hai), par chaho to
   **Authorized redirect URIs** me `http://127.0.0.1:53682/callback` add kar do
6. Dono value daalo:
   ```json
   {"google": {"client_id": "…apps.googleusercontent.com", "client_secret": "…"}}
   ```

## 3. Dropbox

1. <https://www.dropbox.com/developers/apps> → **Create app**
2. Choose an API: **Scoped access**
3. Choose the type of access: **Full Dropbox** (ya *App folder* — kam permission)
4. Name: `RustyFM` → **Create app**
5. **Permissions** tab: `files.content.read`, `files.content.write`, `account_info.read` tick → **Submit**
6. **Settings** tab → **App key** / **App secret**
7. **Redirect URIs** me `http://127.0.0.1:53682/callback` add karo → **Add**
8. Daalo:
   ```json
   {"dropbox": {"client_id": "APP-KEY", "client_secret": "APP-SECRET"}}
   ```

---

## Client ID code me bake karna (optional, best UX)

`src/oauth.rs` me `client_creds()` sabse pehle `oauth.json` dekhta hai, phir env var,
phir hardcoded default. Public repo me secret na daalo — sirf client ID:

```rust
// src/oauth.rs
const BAKED: [(&str, &str); 3] = [
    ("microsoft", "YOUR-MS-CLIENT-ID"),
    ("google",    "YOUR-GOOGLE-CLIENT-ID.apps.googleusercontent.com"),
    ("dropbox",   "YOUR-DROPBOX-APP-KEY"),
];
```

Google ka client secret public client me "secret" nahi hota, par repo me daalna phir bhi
avoid karo — user apna `oauth.json` bana le, ya release build me env var se aaye.

## Token kahan jaata hai

```
~/.config/rustyfm/tokens.json   (chmod 600)
```

Sirf refresh token, us machine pe. Koi server nahi, koi telemetry nahi. Logout:
`oauth::logout(key)` — file se entry hat jaati hai.

## Mount kaise hota hai

Login ke baad app token ko `rclone config create` se rclone me likh deta hai, phir
**Mount** dabane pe:

```
rclone mount onedrive: ~/Cloud/onedrive --vfs-cache-mode writes --daemon
```

Files normal folder ki tarah dikhti hain. Unmount: `fusermount -u ~/Cloud/onedrive`.

## Checklist (release se pehle)

- [ ] Teeno apps register ho gaye, redirect URI `http://127.0.0.1:53682/callback`
- [ ] Client IDs `oauth.json` ya baked const me
- [ ] `rclone` package recommend me daala (`packaging/control.in`: `Recommends: rclone`)
- [ ] Token file mode 0600 (code khud set karta hai)
- [ ] Logout button test kiya
- [ ] Google consent screen publish (warna sirf test users)
