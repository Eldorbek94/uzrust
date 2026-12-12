#!/bin/sh
# uzrust'ni Linux yoki macOS'ga o'rnatadi (Rust shart emas):
#   curl -fsSL https://raw.githubusercontent.com/Eldorbek94/uzrust/main/ornatish.sh | sh
set -eu

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)               nom=linux-x86_64 ;;
  Darwin-arm64|Darwin-aarch64) nom=macos-arm64 ;;
  Darwin-x86_64)              nom=macos-x86_64 ;;
  *) echo "xato: bu tizim uchun tayyor dastur yo'q: $(uname -s) $(uname -m)"
     echo "Rust bilan o'rnating: cargo install --git https://github.com/Eldorbek94/uzrust"; exit 1 ;;
esac

papka="${UZRUST_PAPKA:-$HOME/.local/bin}"
url="https://github.com/Eldorbek94/uzrust/releases/latest/download/uzrust-$nom.tar.gz"
vaqt="$(mktemp -d)"
trap 'rm -rf "$vaqt"' EXIT

echo "Yuklanmoqda: $url"
curl -fsSL "$url" | tar -xz -C "$vaqt"
mkdir -p "$papka"
install -m 755 "$vaqt/uzrust/uzrust" "$papka/uzrust"
"$papka/uzrust" versiya
echo "uzrust o'rnatildi: $papka/uzrust"

case ":$PATH:" in
  *":$papka:"*) echo "Sinab ko'ring: uzrust muloqot" ;;
  *) echo "Diqqat: $papka PATH'da yo'q. ~/.bashrc yoki ~/.zshrc ga qo'shing:"
     echo "  export PATH=\"$papka:\$PATH\"" ;;
esac
