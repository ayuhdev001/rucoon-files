# Cloud accounts

RustyFM does not talk to OneDrive / Google Drive / Dropbox APIs by itself and never
stores a token. It drives **rclone**, which owns the OAuth tokens and exposes the
remote as a normal folder. The app only lists remotes, mounts and unmounts them.

## 1. Install rclone

```bash
sudo apt install rclone        # Debian / Ubuntu
sudo dnf install rclone        # Fedora
sudo pacman -S rclone          # Arch
rclone version                 # check
```

## 2. Connect an account (`rclone config`)

The app's **Cloud accounts** window has an **Add account** button that opens a
terminal with `rclone config`. You can also run it yourself.

### OneDrive

```
n                   # new remote
name> onedrive
Storage> onedrive
client_id>          # blank = rclone's own client ID
client_secret>      # blank
region> global
Edit advanced config? n
Use web browser to automatically authenticate? y
```

Approve in the browser, then save with `y`.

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

### Dropbox

```
n
name> dropbox
Storage> dropbox
client_id>      # blank
client_secret>  # blank
Edit advanced config? n
Use web browser? y
```

Want your own OAuth app instead of rclone's client ID? See
[`REGISTER_APPS.md`](REGISTER_APPS.md).

## 3. Mount from the app

Open RustyFM → header **cloud icon** → **Mount** next to the account. The folder
appears at:

```
~/Cloud/onedrive
~/Cloud/gdrive
```

Use it like any other folder — copy, rename and delete work (`--vfs-cache-mode writes`).

Manual equivalent:

```bash
rclone mount onedrive: ~/Cloud/onedrive --vfs-cache-mode writes --daemon
fusermount -u ~/Cloud/onedrive      # unmount
```

## 4. Auto-mount at login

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

- The rclone token lives in `~/.config/rclone/rclone.conf` — `chmod 600` it
- Encrypt the config: `rclone config` → `s` (set configuration password)
- RustyFM never reads or stores a token; it only runs `rclone`
- `rclone mount` uses FUSE, no root required

## Troubleshooting

| Problem | Fix |
| --- | --- |
| "rclone is not installed" | `sudo apt install rclone` |
| Mount fails | `rclone mount onedrive: ~/Cloud/onedrive -vv` and read the error |
| Empty folder | `rclone lsd onedrive:` — check the remote actually has data |
| Token expired | `rclone config reconnect onedrive:` |
| Unmount fails | `fusermount -uz ~/Cloud/onedrive` |
