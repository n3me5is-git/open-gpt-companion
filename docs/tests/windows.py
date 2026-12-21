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
    installer = out / (prefix + '-setup.exe')
    portable = out / (prefix + '-portable.zip')
    binary = base / 'open-gpt-companion.exe'
    for exe in (installer, binary):
        if exe.stat().st_size < 64 or exe.read_bytes()[:2] != b'MZ':
            raise ValueError('Invalid Windows executable')
    with zipfile.ZipFile(portable, 'x', compression=zipfile.ZIP_STORED) as archive:
        archive.write(binary, 'Open-GPT-Companion-Portable.exe')
        archive.writestr('README.txt', 'Extract before running. Keep the executable name. Settings, cookies and profiles are in Data beside the app. Protect this folder. Close other copies before updating. Requires Windows x64 and WebView2.\r\n')
        archive.write(root / 'LICENSE', 'LICENSE.txt')
    sums = out / 'SHA256SUMS.txt'
    if set(out.iterdir()) != {installer, portable, sums}:
        raise ValueError('Unexpected public asset')
    sums.write_bytes(''.join(f'{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n'
                             for p in (installer, portable)).encode('ascii'))


if __name__ == '__main__':
    package(Path.cwd())
