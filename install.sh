#!/bin/bash
# Claudepop installer for macOS. Counterpart of install.ps1.
#
# All hook-management logic lives in the executable so it can be unit-tested and
# reused across platforms. This script:
#   1. locates the built binary, or downloads a release instead
#   2. installs it to a stable location (never `target/`, which `cargo clean`
#      deletes — hooks pointing there would break on the next rebuild)
#   3. registers hooks and autostart against the installed copy
#
# Run:  curl -fsSL https://raw.githubusercontent.com/lucoo01/claudepop/master/install.sh | bash
#       ./install.sh --no-autostart
#       ./install.sh --version v0.4.0
#       ./install.sh --uninstall

set -euo pipefail

REPO='lucoo01/claudepop'
ASSET='claudepop-macos-universal.tar.gz'

fail() {
  echo "错误：$*" >&2
  exit 1
}

uninstall=false
no_autostart=false
version='latest'
given_exe=''
while [ $# -gt 0 ]; do
  case "$1" in
    --uninstall) uninstall=true ;;
    --no-autostart) no_autostart=true ;;
    --version) version="${2:?--version 需要一个版本号}"; shift ;;
    --exe) given_exe="${2:?--exe 需要一个路径}"; shift ;;
    -h|--help)
      cat <<'USAGE'
用法：install.sh [--version <版本>] [--no-autostart] [--exe <路径>] [--uninstall]
  --version <版本>   安装指定 Release（如 v0.4.0），默认最新版
  --no-autostart     不注册开机自启
  --exe <路径>       不下载、不复制，直接使用这个可执行文件
  --uninstall        移除 hooks、开机自启与安装目录，保留配置
USAGE
      exit 0
      ;;
    *) fail "未知参数：$1（用 --help 查看用法）" ;;
  esac
  shift
done

install_dir="$HOME/.local/bin"
installed="$install_dir/claudepop"
workdir=''

if $uninstall; then
  target="$installed"
  if [ -n "$given_exe" ]; then target="$given_exe"; fi
  [ -x "$target" ] || fail "找不到可执行文件：$target"
  "$target" uninstall
  "$target" autostart off
  pkill -x claudepop 2>/dev/null || true
  rm -f "$installed"
  echo "已移除 hooks、开机自启与安装目录。"
  echo "用户配置保留在 ~/Library/Application Support/claudepop（如需彻底清理请手动删除）。"
  exit 0
fi

# A piped script has no home directory to look in, so it always downloads; a
# script sitting next to a build tree prefers that build.
find_local_build() {
  [ -n "${BASH_SOURCE[0]:-}" ] || return 0
  local root candidate
  root="$(cd "$(dirname "$BASH_SOURCE[0]")" && pwd)"
  for candidate in "$root/src-tauri/target/release/claudepop" \
                  "$root/src-tauri/target/universal-apple-darwin/release/claudepop"; do
    if [ -x "$candidate" ]; then
      echo "$candidate"
      return 0
    fi
  done
  return 0
}

# Sets `source_exe`; never called in a subshell: the cleanup trap must outlive it.
download() {
  local url
  if [ "$version" = 'latest' ]; then
    url="https://github.com/$REPO/releases/latest/download/$ASSET"
  else
    url="https://github.com/$REPO/releases/download/v${version#v}/$ASSET"
  fi
  workdir="$(mktemp -d "${TMPDIR:-/tmp}/claudepop.XXXXXX")"
  # shellcheck disable=SC2064
  trap 'rm -rf "$workdir"' EXIT
  echo "下载：$url"
  curl -fSL --retry 3 -o "$workdir/$ASSET" "$url" || fail "下载失败：$url"
  tar -xzf "$workdir/$ASSET" -C "$workdir" claudepop || fail "解压失败：$ASSET"
  source_exe="$workdir/claudepop"
}

source_exe="$given_exe"
if [ -z "$source_exe" ]; then
  source_exe="$(find_local_build)"
fi
if [ -z "$source_exe" ]; then
  download
fi
[ -f "$source_exe" ] || fail "找不到可执行文件：$source_exe"
echo "源可执行文件：$source_exe"

if [ "$source_exe" != "$installed" ]; then
  mkdir -p "$install_dir" || fail "无法创建目录：$install_dir"
  # The running daemon owns the socket a new one needs; stop it first.
  pkill -x claudepop 2>/dev/null || true
  sleep 0.4
  command install -m 755 "$source_exe" "$installed" || fail "无法写入：$installed"
  echo "已安装到：$installed"
fi

"$installed" install || fail "hooks 写入失败，请查看上面的输出"

if ! $no_autostart; then
  if "$installed" autostart on; then
    echo "已注册开机自启（LaunchAgent）。"
  else
    echo "警告：开机自启未写入，可稍后在设置里打开。" >&2
  fi
fi

if ! "$installed" status | grep -q 'daemon: running'; then
  # Detached from this terminal: no inherited stdio, and no hang-up when the
  # tab closes.
  nohup "$installed" daemon </dev/null >/dev/null 2>&1 &
  # The window toolkit needs a moment before the daemon accepts connections.
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    sleep 0.5
    if "$installed" status | grep -q 'daemon: running'; then break; fi
  done
fi

echo
echo "完成。"
echo "重启 Claude Code 会话使 hooks 生效（hooks 只对新会话加载）。"
echo "自检：\"$installed\" status"
echo "预览样式：\"$installed\" demo"
"$installed" status
