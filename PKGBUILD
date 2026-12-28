# Maintainer: davidykmisha2015-prog <davidykmisha2015@gmail.com>
pkgname=foxvim
pkgver=0.1.7
pkgrel=1
pkgdesc="A minimal, fast modal text editor inspired by Vim, written in Rust"
arch=('x86_64' 'aarch64')
url="https://github.com/davidykmisha2015-prog/FoxVim"
license=('GPL-3.0-only')
depends=('gcc-libs')
makedepends=('cargo')
options=('!lto')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

prepare() {
    cd "FoxVim-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    cargo fetch --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
    cd "FoxVim-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR=target
    cargo build --release --offline
}

check() {
    cd "FoxVim-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    cargo test --offline
}

package() {
    cd "FoxVim-$pkgver"
    install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
    ln -sf "$pkgname" "$pkgdir/usr/bin/fvim"
    install -Dm644 "README.md" "$pkgdir/usr/share/doc/$pkgname/README.md"
    if [ -f "LICENSE" ]; then
        install -Dm644 "LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
    fi
}
