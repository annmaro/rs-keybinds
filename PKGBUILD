# Maintainer: annmaro
pkgname=rs-keybinds
pkgver=0.1.0
pkgrel=1
pkgdesc="A lightweight GTK4 layer-shell keybindings cheatsheet modal"
arch=('x86_64' 'aarch64')
url="https://github.com/annmaro/rs-keybinds"
license=('MIT')
depends=('gtk4' 'gtk4-layer-shell')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::$url/archive/v$pkgver.tar.gz")
sha256sums=('SKIP')

prepare() {
  cd "$pkgname-$pkgver"
  export RUSTUP_TOOLCHAIN=stable
  cargo fetch --locked --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
  cd "$pkgname-$pkgver"
  export RUSTUP_TOOLCHAIN=stable
  export CARGO_TARGET_DIR=target
  cargo build --frozen --release --all-features
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
  install -Dm644 "rs-keybinds.desktop" "$pkgdir/usr/share/applications/rs-keybinds.desktop"
  install -Dm644 "default-config.toml" "$pkgdir/usr/share/doc/$pkgname/default-config.toml"
  install -Dm644 "style.css" "$pkgdir/usr/share/doc/$pkgname/style.css"
}
