# Cloud accounts in RustyFM

RustyFM does **not** talk to OneDrive / Google Drive / Dropbox APIs itself and never
stores a token. It drives **rclone**, which owns the OAuth tokens and exposes the
remote as a normal folder. The app only lists remotes, mounts and unmounts them.

So the flow is: rclone does the login once, RustyFM shows the folder.

## 1. Install rclone

```bash
# Debian / Ubuntu
sudo apt install rclone
# Fedora
sudo dnf install rclone
# Arch
sudo pacman -S rclone
```

Check: `rclone version`

## 2. Connect an account (`rclone config`)

The app's **Cloud accounts** window has an "Add account" button that opens a
terminal with `rclone config`. You can also run it yourself.

### OneDrive

```
n                   # new remote
name> onedrive      # koi bhi naam
Storage> onedrive   # ya list me number
client_id>          # blank = rclone ka apna client ID (easiest)
client_secret>      # blank
region> global
Edit advanced config? n
Use web browser to automatically authenticate? y
```
Browser khulta hai, Microsoft account se login karo, Allow dabao. Config save: `y`.

Apna Azure app chahiye to:

1. <https://portal.azure.com> → **Microsoft Entra ID** → **App registrations** → **New registration**
2. Name: `RustyFM`, Supported account types: **Personal Microsoft accounts** (ya "Accounts in any org + personal")
3. **Redirect URI**: platform *Mobile and desktop applications* → `http://127.0.0.1:53682/`
4. **Certificates & secrets**: kuch nahi chahiye (public client, PKCE)
5. **API permissions** → Microsoft Graph → Delegated: `Files.ReadWrite.All`, `offline_access`, `User.Read`
6. **Overview** se *Application (client) ID* copy karo, `rclone config` me `client_id` me daalo

### Google Drive

```
n
name> gdrive
Storage> drive
client_id>      # blank
client_secret>  # blank
scope> 1        # full access
root_folder_id> # blank
service_account_file> # blank
Edit advanced config? n
Use web browser? y
```

Apna Google app chahiye to:

1. <https://console.cloud.google.com> → naya project
2. **APIs & Services → Library** → *Google Drive API* → Enable
3. **OAuth consent screen** → External → app name + your email → Save
4. **Credentials → Create credentials → OAuth client ID** → type **Desktop app**
5. Client ID + secret copy karo, `rclone config` me daalo
6. Redirect URI ki zarurat nahi — loopback automatic

### Dropbox

```
n
name> dropbox
Storage> dropbox
client_id>      # blank = rclone ka
client_secret>  # blank
Edit advanced config? n
Use web browser? y
```

Apna Dropbox app: <https://www.dropbox.com/developers/apps> → **Create app** →
*Scoped access* → *Full Dropbox* (ya App folder) → Permissions me
`files.content.read`, `files.content.write`, `account_info.read` tick → Submit →
App key / App secret `rclone config` me daalo.

## 3. App me mount karo

RustyFM kholo → header me **cloud icon** (folder-remote) → account ke saamne
**Mount** → folder ban jaata hai:

```
~/Cloud/onedrive
~/Cloud/gdrive
```

Wahi folder normal file manager ki tarah use karo — copy, rename, delete sab
chalta hai (`--vfs-cache-mode writes` ki wajah se).

Manual command (same cheez):

```bash
rclone mount onedrive: ~/Cloud/onedrive --vfs-cache-mode writes --daemon
fusermount -u ~/Cloud/onedrive      # unmount
```

## 4. Login pe auto-mount

`~/.config/systemd/user/rclone-onedrive.service`:

```ini
[Unit]
Description=rclone mount onedrive
After=network-online.target

[Service]
Type=simple
ExecStart=/usr/bin/rclone mount onedrive: %h/Cloud/onedrive --vfs-cache-mode writes
ExecStop=/bin/fusermount -u %h/Cloud/onedrive
Restart=on-failure

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now rclone-onedrive.service
```

## 5. Security

- rclone token `~/.config/rclone/rclone.conf` me rehta hai — `chmod 600` karo
- Config ko encrypt karo: `rclone config` → `s` (Set configuration password)
- RustyFM khud koi token read ya store nahi karta, sirf `rclone` command chalata hai
- `rclone mount` FUSE se chalta hai — root ki zarurat nahi

## Troubleshooting

| Problem | Fix |
| --- | --- |
| "rclone install nahi hai" | `sudo apt install rclone` |
| Mount fail | `rclone mount onedrive: ~/Cloud/onedrive -vv` manually chala ke error dekho |
| Empty folder | `rclone lsd onedrive:` — remote me data hai ya nahi |
| Token expire | `rclone config reconnect onedrive:` |
| Unmount fail | `fusermount -uz ~/Cloud/onedrive` |
