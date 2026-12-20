Name:           rustyfm
Version:        0.1.0
Release:        1%{?dist}
Summary:        Fast GTK4 file manager written in Rust
License:        MIT
URL:            https://github.com/ayuhdev001/rucoon-files
Source0:        %{name}-%{version}.tar.gz
BuildRequires: pkgconfig(gtk4) pkgconfig(glib-2.0)
Requires:       gtk4 glib2 openssl-libs
Recommends:     rclone gvfs-fuse gvfs-backends
%description
Tabs, dual pane, live preview, tags, search, trash and cloud accounts.
All disk work runs off the UI thread.
%prep
%autosetup
%build
cargo build --release
%install
install -Dm755 target/release/rustyfm %{buildroot}%{_bindir}/rustyfm
install -Dm644 packaging/rustyfm.desktop %{buildroot}%{_datadir}/applications/rustyfm.desktop
install -Dm644 packaging/rustyfm.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/rustyfm.svg
%files
%{_bindir}/rustyfm
%{_datadir}/applications/rustyfm.desktop
%{_datadir}/icons/hicolor/scalable/apps/rustyfm.svg
%license LICENSE
%changelog
