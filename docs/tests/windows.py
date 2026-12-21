"""Finish the Windows distribution using only explicitly selected build outputs."""
import hashlib
import json
from pathlib import Path
import zipfile


def package(root):
    version = json.loads((root / 'package.json').read_text(encoding='utf-8'))['version']
    prefix = f'Open-GPT-Companion-v{version}-x64'
    out = root / 'release-assets'
    base = root / 'src-tauri/target/release'
    personal = out / (prefix + '-setup.exe')
    system = out / (prefix + '-all-users-setup.exe')
    portable = out / (prefix + '-portable.zip')
    binary = base / 'open-gpt-companion.exe'
    candidates = list((base / 'bundle/nsis').glob(f'*_{version}_x64-setup.exe'))
    if len(candidates) != 1:
        raise ValueError('Expected exactly one all-users installer')
    for exe in (personal, candidates[0], binary):
        if exe.stat().st_size < 64 or exe.read_bytes()[:2] != b'MZ':
            raise ValueError('Invalid Windows executable')
    if candidates[0].read_bytes() == personal.read_bytes():
        raise ValueError('Installers must have distinct scopes')
    system.write_bytes(candidates[0].read_bytes())
    with zipfile.ZipFile(portable, 'x', compression=zipfile.ZIP_STORED) as archive:
        archive.write(binary, 'Open-GPT-Companion-Portable.exe')
        archive.writestr('README.txt', 'Extract before running. Keep the executable name. Settings, cookies and profiles are in Data beside the app. Protect this folder. Close other copies before updating. Requires Windows x64 and WebView2.\r\n')
        archive.write(root / 'LICENSE', 'LICENSE.txt')
    sums = out / 'SHA256SUMS.txt'
    if set(out.iterdir()) != {personal, system, portable, sums}:
        raise ValueError('Unexpected public asset')
    sums.write_bytes(''.join(f'{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n'
                             for p in (personal, system, portable)).encode('ascii'))


if __name__ == '__main__':
    package(Path.cwd())
