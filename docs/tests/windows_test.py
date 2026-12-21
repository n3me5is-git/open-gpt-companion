import tempfile
import unittest
from pathlib import Path
from zipfile import ZipFile
from windows import package


class Distribution(unittest.TestCase):
    def test_isolated_portable(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            out = root / 'release-assets'
            out.mkdir()
            prefix = 'Open-GPT-Companion-v1.2.3-x64'
            (root / 'package.json').write_text('{"version":"1.2.3"}')
            (root / 'LICENSE').write_text('MIT')
            (out / (prefix + '-setup.exe')).write_bytes(b'MZ' + b'A'*128)
            (out / 'SHA256SUMS.txt').touch()
            b = root / 'src-tauri/target/release'
            nsis = b / 'bundle/nsis'
            nsis.mkdir(parents=True)
            machine = nsis / 'Demo_1.2.3_x64-setup.exe'
            machine.write_bytes(b'MZ' + b'A'*128)
            (b / 'open-gpt-companion.exe').write_bytes(b'MZ' + b'C'*128)
            (b / 'settings.json').touch()
            with self.assertRaises(ValueError):
                package(root)
            machine.write_bytes(b'MZ' + b'B'*128)
            package(root)
            with ZipFile(out / (prefix + '-portable.zip')) as archive:
                self.assertEqual(set(archive.namelist()), {'Open-GPT-Companion-Portable.exe','README.txt','LICENSE.txt'})
                self.assertIsNone(archive.testzip())
            self.assertEqual(len((out / 'SHA256SUMS.txt').read_text().splitlines()), 3)


if __name__ == '__main__':
    unittest.main()
