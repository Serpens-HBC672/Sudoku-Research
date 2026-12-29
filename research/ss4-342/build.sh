#!/usr/bin/env bash
set -euo pipefail
dest="$1"; mkdir -p "$dest/bin" "$dest/runtime" "$dest/input"
dest="$(realpath "$dest")"
root="$(pwd)"
sdk_base="$(dotnet --list-sdks | awk '$1=="9.0.321" {gsub(/[][]/,"",$2);print $2}')"
test -n "$sdk_base"
sdk="$sdk_base/9.0.321"; dotnet_root="$(dirname "$sdk_base")"
runtime_ver=9.0.23
test -d "$dotnet_root/shared/Microsoft.NETCore.App/$runtime_ver"
curl --retry 4 -fsSL https://github.com/kyoyama-kazusa/Sudoku/releases/download/v3.4.2/SudokuStudio_v3.4.2.zip -o "$dest/SS342.zip"
echo "41221a622a3f294ad5e2e82a1da5b396ad163c04808e0f83d0840781c0a3e2ca  $dest/SS342.zip" | sha256sum -c -
unzip -jo "$dest/SS342.zip" 'win10-x64/Sudoku.Analytics.dll' 'win10-x64/Sudoku.Core.dll' 'win10-x64/Puzzles.Core.dll' 'win10-x64/SystemExtensions.dll' -d "$dest/bin"
(
 cd "$dest/bin"
 cat <<'EOF' | sha256sum -c -
b2955f9e196f0a01cc40ab84e31ae80532888d24f74ed701b13cc34c1653aa68  Sudoku.Analytics.dll
34e209fc92ade1a311d1aa6a3c268a3c1fa00502dfc1a8c83585328e73393dd6  Sudoku.Core.dll
01b3792d68c574f128c0fcd2444002d6b685b6c485927df2d471c6f8c7e0db62  Puzzles.Core.dll
fd6d819931d820c8a0911b2fdc3e49fce9ed74be0bffe74bfaa51ce12c10154d  SystemExtensions.dll
EOF
)
rm "$dest/SS342.zip"
declare -a refs=()
for dll in "$dotnet_root/packs/Microsoft.NETCore.App.Ref/$runtime_ver/ref/net9.0/"*.dll "$dest/bin/"*.dll; do refs+=("-r:$dll"); done
dotnet exec "$sdk/Roslyn/bincore/csc.dll" -nologo -langversion:preview -nullable:enable -optimize+ -target:exe -out:"$dest/bin/SSHarness.dll" "${refs[@]}" "$root/research/ss4-342/Program.cs"
printf '%s\n' '{"runtimeOptions":{"tfm":"net9.0","framework":{"name":"Microsoft.NETCore.App","version":"9.0.23"},"rollForward":"Disable"}}' > "$dest/bin/SSHarness.runtimeconfig.json"
gcc -O3 -std=c11 -Wall -Wextra -Werror -o "$dest/bin/verify" "$root/research/ss4-342/verify.c"
cp "$dotnet_root/dotnet" "$dest/runtime/"
mkdir -p "$dest/runtime/host/fxr" "$dest/runtime/shared/Microsoft.NETCore.App"
cp -a "$dotnet_root/host/fxr/$runtime_ver" "$dest/runtime/host/fxr/"
cp -a "$dotnet_root/shared/Microsoft.NETCore.App/$runtime_ver" "$dest/runtime/shared/Microsoft.NETCore.App/"
"$dest/runtime/dotnet" --list-runtimes
python3 "$root/research/ss4-342/prepare.py" "$dest/input"
(
 cd "$dest"
 find bin runtime input -type f -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS
)
