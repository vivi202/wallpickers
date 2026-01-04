# Maintainer: Vincenzo Marturano <mart.vivi@hotmail.it>
pkgname=wallpickers
pkgver=0.1.0
pkgrel=1
epoch=0
pkgdesc="A simple wallpaper picker"
arch=('x86_64')
url="https://github.com/vivi202/wallpickers"
license=('MIT')
groups=()
depends=(
    'webkit2gtk-4.1'
    'gtk3'
  )
makedepends=(
    'rust'
    'rust-wasm'
    'cargo-tauri'
    'trunk'
    'git'
  )
checkdepends=()
optdepends=()
provides=()
conflicts=()
replaces=()
backup=()
options=('!debug')
changelog=
source=($pkgname-$pkgver::git+https://github.com/vivi202/wallpickers.git)
noextract=()
sha256sums=('SKIP')
validpgpkeys=()

prepare() {
  echo "No prepare step needed"
}

build() {
  cd "$srcdir/$pkgname-$pkgver"
  cargo tauri build 
}

check() {
  echo "No check step needed"
}

package() {
  cd "$srcdir/$pkgname-$pkgver"

  # Create directories
  install -dm755 "$pkgdir/usr/share/$pkgname/config"

  # Copy all config files
  cp -r config/* "$pkgdir/usr/share/$pkgname/config/"

  # Install binary
  install -Dm755 "target/release/$pkgname" \
    "$pkgdir/usr/bin/$pkgname"
}


