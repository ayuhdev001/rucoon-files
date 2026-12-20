# Maintainer: Ayush Sahoo <ayush.stack001@gmail.com>
pkgname=rustyfm
pkgver=0.1.0
pkgrel=1
pkgdesc="Fast GTK4 file manager written in Rust"
arch=('x86_64' 'aarch64')
url="https://github.com/ayuhdev001/rucoon-files"
license=('MIT')
depends=('gtk4' 'glib2' 'gcc-libs' 'openssl')
makedepends=('cargo' 'rust')
optdepends=('rclone: cloud accounts' 'gvfs: network shares and system accounts')
source=("$pkgname-$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$srcdir/$pkgname-$pkgver"
  CARGO_PROFILE_RELEASE_LTO=false cargo build --release
}

package() {
  cd "$srcdir/$pkgname-$pkgver"
  install -Dm755 target/release/rustyfm "$pkgdir/usr/bin/rustyfm"
  install -Dm644 packaging/rustyfm.desktop "$pkgdir/usr/share/applications/rustyfm.desktop"
  install -Dm644 packaging/rustyfm.svg "$pkgdir/usr/share/icons/hicolor/scalable/apps/rustyfm.svg"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
