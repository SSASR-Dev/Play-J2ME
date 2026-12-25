#!/usr/bin/env python3
"""Builds the port: python3 build.py [data] [web] [linux] [windows] [android] [all]

Without arguments it builds the program for this computer. Everything goes into dist/. All versions need the two original games
in orig/ (see README.md), Python 3 with Pillow and NumPy, and Rust from https://rustup.rs. Besides:

  web       rustup target add wasm32-unknown-unknown
  linux     on Linux: a C compiler and the headers of ALSA and udev (Debian: libasound2-dev libudev-dev)
  windows   on Windows: nothing. Elsewhere: rustup target add x86_64-pc-windows-gnu, pip install cargo-zigbuild ziglang
  android   Java 17 or newer, the Android SDK (ANDROID_HOME) with build-tools, a platform and an NDK, and
            rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android"""
import glob
import os
import platform
import shutil
import subprocess
import sys
import zipfile

ROOT = os.path.dirname(os.path.abspath(__file__))
BUILD, DIST = os.path.join(ROOT, 'build'), os.path.join(ROOT, 'dist')
NAME = 'ssasr-j2me'
WINDOWS = os.name == 'nt'
GLIBC = '2.28'                          # the oldest Linux systems that should run the program, if cargo-zigbuild is there
ANDROID = {'arm64-v8a': 'aarch64-linux-android', 'armeabi-v7a': 'armv7-linux-androideabi', 'x86_64': 'x86_64-linux-android'}
MIN_ANDROID = 21


def run(*command, **more):
    print('$', ' '.join(map(str, command)), flush=True)
    if subprocess.run(command, cwd=ROOT, **more).returncode:
        sys.exit('This command failed: ' + ' '.join(map(str, command)))


def cargo(target, *options, env=None, zig=False):
    run('cargo', 'zigbuild' if zig else 'build', '--release', '--target', target, *options, env=dict(os.environ, **(env or {})))


def output(target, name):
    return os.path.join(ROOT, 'target', target, 'release', name)


def fresh(*path):
    folder = os.path.join(DIST, *path)
    shutil.rmtree(folder, ignore_errors=True)
    os.makedirs(folder)
    return folder


def data():
    sources = [p for f in ('orig/*.jar', 'orig.sha256', 'data/*.py', 'texts/*.json', 'assets/*') for p in glob.glob(os.path.join(ROOT, f))]
    result = os.path.join(BUILD, 'game.data')
    jars = [p for p in sources if p.endswith('.jar')]
    if len(jars) < 2 or not os.path.exists(result) or max(map(os.path.getmtime, sources)) > os.path.getmtime(result):
        run(sys.executable, os.path.join(ROOT, 'data', 'bundle.py'), BUILD)


def web():
    cargo('wasm32-unknown-unknown', '--lib')
    out = fresh('web')
    for f in glob.glob(os.path.join(ROOT, 'web', '*')) + glob.glob(os.path.join(BUILD, 'icon-*.png')) + [os.path.join(BUILD, 'game.data')]:
        shutil.copy(f, out)
    shutil.copy(output('wasm32-unknown-unknown', 'ssasr_j2me.wasm'), os.path.join(out, 'ssasr.wasm'))
    print('dist/web: put it on a web server, or try it with: python3 -m http.server -d dist/web 8000')


def package(target, program, system):
    out = fresh(system)
    shutil.copy(output(target, 'ssasr-j2me-desktop' + ('.exe' if system == 'windows' else '')), os.path.join(out, program))
    print('dist/%s/%s' % (system, program))


def linux():
    machine = platform.machine()
    target = machine + '-unknown-linux-gnu'
    # The headers of the libraries are those of this computer, so this only builds for its own processor.
    zig = shutil.which('cargo-zigbuild') is not None
    # Its libraries may need a newer glibc than the program does. That is no problem, players have their own.
    flags = {'RUSTFLAGS': '-C link-arg=-Wl,--allow-shlib-undefined'} if zig else None
    cargo(target + ('.' + GLIBC if zig else ''), '-p', 'ssasr-j2me-desktop', env=flags, zig=zig)
    package(target, NAME, 'linux')


def windows():
    target = 'x86_64-pc-windows-' + ('msvc' if WINDOWS else 'gnu')
    cargo(target, '-p', 'ssasr-j2me-desktop', zig=not WINDOWS)
    package(target, NAME + '.exe', 'windows')


def newest(*path):
    found = glob.glob(os.path.join(*path))
    if not found:
        sys.exit('The Android SDK has no ' + os.path.join(*path))
    return max(found, key=lambda p: [int(n) if n.isdigit() else 0 for n in os.path.basename(p).replace('-', '.').split('.')])


def android():
    sdk = os.environ.get('ANDROID_HOME') or os.environ.get('ANDROID_SDK_ROOT') or os.path.expanduser('~/Android/Sdk')
    tools, base = newest(sdk, 'build-tools', '*'), os.path.join(newest(sdk, 'platforms', 'android-*'), 'android.jar')
    clang = os.path.join(newest(sdk, 'ndk', '*'), 'toolchains', 'llvm', 'prebuilt', '*', 'bin')
    clang = newest(clang)
    exe, bat = ('.exe', '.bat') if WINDOWS else ('', '')
    work = os.path.join(BUILD, 'android')
    shutil.rmtree(work, ignore_errors=True)
    for d in ('java', 'res/mipmap-xxxhdpi', 'dex'):
        os.makedirs(os.path.join(work, d))
    shutil.copy(os.path.join(BUILD, 'icon-192.png'), os.path.join(work, 'res', 'mipmap-xxxhdpi', 'icon.png'))

    resources, apk = os.path.join(work, 'resources.zip'), os.path.join(work, 'game.apk')
    run(os.path.join(tools, 'aapt2' + exe), 'compile', '--dir', os.path.join(work, 'res'), '-o', resources)
    run(os.path.join(tools, 'aapt2' + exe), 'link', '-I', base, '--manifest', os.path.join(ROOT, 'android', 'AndroidManifest.xml'),
        '--min-sdk-version', str(MIN_ANDROID), '--target-sdk-version', '35', '-o', apk, resources)
    sources = glob.glob(os.path.join(ROOT, 'android', 'java', '**', '*.java'), recursive=True)
    run('javac', '-nowarn', '-Xlint:-options', '--release', '8', '-cp', base, '-d', os.path.join(work, 'java'), *sources)
    run(os.path.join(tools, 'd8' + bat), '--release', '--min-api', str(MIN_ANDROID), '--lib', base, '--output', os.path.join(work, 'dex'),
        *glob.glob(os.path.join(work, 'java', '**', '*.class'), recursive=True))
    with zipfile.ZipFile(apk, 'a') as z:
        z.write(os.path.join(work, 'dex', 'classes.dex'), 'classes.dex', zipfile.ZIP_DEFLATED)
        z.write(os.path.join(BUILD, 'game.data'), 'assets/game.data', zipfile.ZIP_STORED)
        for abi, target in ANDROID.items():
            compiler = os.path.join(clang, target.replace('armv7-', 'armv7a-') + str(MIN_ANDROID) + '-clang' + ('.cmd' if WINDOWS else ''))
            cargo(target, '-p', 'ssasr-j2me-android', env={'CARGO_TARGET_%s_LINKER' % target.upper().replace('-', '_'): compiler})
            z.write(output(target, 'libssasr_j2me_android.so'), 'lib/%s/libssasr_j2me_android.so' % abi, zipfile.ZIP_DEFLATED)

    # Updates only install over a version with the same key, so keep it. KEYSTORE and KEYSTORE_PASSWORD use another one.
    key, password = os.environ.get('KEYSTORE'), os.environ.get('KEYSTORE_PASSWORD', 'android')
    if not key:
        key = os.path.expanduser('~/.android/debug.keystore')
        if not os.path.exists(key):
            os.makedirs(os.path.dirname(key), exist_ok=True)
            run('keytool', '-genkeypair', '-keystore', key, '-storepass', 'android', '-keypass', 'android', '-alias', 'androiddebugkey',
                '-dname', 'CN=Android Debug,O=Android,C=US', '-keyalg', 'RSA', '-validity', '10000')
    out = os.path.join(fresh('android'), NAME + '.apk')
    run(os.path.join(tools, 'zipalign' + exe), '-P', '16', '-f', '4', apk, out)
    run(os.path.join(tools, 'apksigner' + bat), 'sign', '--ks', key, '--ks-pass', 'env:KEY_PASSWORD', out, env=dict(os.environ, KEY_PASSWORD=password))
    for f in glob.glob(out + '.idsig'):
        os.remove(f)
    print('dist/android/%s.apk' % NAME)


def main():
    targets = {'web': web, 'linux': linux, 'windows': windows, 'android': android}
    wanted = sys.argv[1:] or ['windows' if WINDOWS else 'linux']
    if 'all' in wanted:
        wanted = [t for t in targets if not (t == 'linux' and WINDOWS)]
    if any(w not in targets and w != 'data' for w in wanted):
        sys.exit(__doc__)
    data()
    for w in wanted:
        if w in targets:
            targets[w]()


if __name__ == '__main__':
    main()
