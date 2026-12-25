#!/bin/sh
# Plays tests/scripts/*.txt with the original classes from the JAR, with the port on this computer and with the port in
# WebAssembly, and compares every frame. The additions of the port are off for this.
#   tests/check.sh        T=pattern picks scripts, P=number of scripts at once. Needs Java 17 and Node.
cd "$(dirname "$(readlink -f "$0")")/.."
export J="${JAVA_HOME:-/usr/lib/jvm/java-17-openjdk-amd64}/bin"
W=build/tests
JAR=orig/SonicRacing_Samsung_GT_S8000_EN_IGP_EU_TS_128.jar
if [ "$1" = one ]; then
  S=$2; N=$(basename "$S" .txt)
  rm -f "$W/$N".*.log
  R=$("$J/java" -XX:+UnlockDiagnosticVMOptions -XX:-BytecodeVerificationRemote -Djava.awt.headless=true --add-exports java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED -cp "$W/classes" Original "$JAR" "$S" "$W/$N.orig.log" 2>"$W/$N.orig.err")
  target/release/replay "$S" "$W/$N.rust.log" < "$W/original.bin" >/dev/null 2>&1
  node tests/wasm.mjs "$W/original.bin" "$S" "$W/$N.wasm.log" >/dev/null
  bad=
  for K in rust wasm; do
    [ -s "$W/$N.orig.log" ] && cmp -s "$W/$N.orig.log" "$W/$N.$K.log" && continue
    bad="$bad $K ($(diff "$W/$N.orig.log" "$W/$N.$K.log" | grep -c '^<'), first $(diff "$W/$N.orig.log" "$W/$N.$K.log" | sed -n '2s/^[<>] //p'))"
  done
  if [ -z "$bad" ]; then echo "$N: identical, $R"; else echo "$N: DIFFERS in frames from$bad; $R"; exit 1; fi
  exit 0
fi
mkdir -p "$W/classes"
"$J/javac" -nowarn --add-exports java.base/jdk.internal.org.objectweb.asm=ALL-UNNAMED -d "$W/classes" $(find tests/original -name '*.java') 2>&1 | grep error && exit 1
cargo build --release --bin replay -q || exit 1
cargo build --release --lib --target wasm32-unknown-unknown -q || exit 1
python3 data/bundle.py --original "$W/original.bin" || exit 1
ls tests/scripts/${T:-*}.txt | xargs -P "${P:-6}" -n 1 tests/check.sh one
