"""Assemble only public website files, attribution and matching sources."""
import hashlib
import json
from pathlib import Path
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parent
SITE = ROOT / 'dist/site'
PUBLIC = {'index.html', 'sw.js', 'notices.txt', 'source.zip'}
SOURCES = ['LICENSE', 'README.md', 'THIRD_PARTY.md', 'Cargo.lock', 'Cargo.toml',
           'build.py', 'site_build.py', '.cargo/config.toml', 'licenses/*',
           'player/Cargo.toml', 'player/src/*.rs', 'player/src/*.gml', 'player/tests/*.rs',
           'recover/Cargo.toml', 'recover/src/**/*.rs', 'recover/examples/*.rs',
           'web/*.js', 'web/*.html', 'web/*.css', 'web/*.json']


def bundle():
    metadata = json.loads(subprocess.check_output([
        'cargo', 'metadata', '--locked', '--format-version', '1',
        '--filter-platform', 'wasm32-unknown-unknown'], cwd=ROOT))
    notes = ['Pocket Replay\nhttps://github.com/SamG-Coder/PocketReplay\n'
             'Corresponding sources are available in source.zip next to this file.']
    seen = set()

    def notice(path, label):
        text = path.read_text(encoding='utf-8-sig', errors='replace').strip()
        if text not in seen:
            seen.add(text)
            notes.append(label + '\n\n' + text)

    with ZipFile(SITE/'source.zip', 'w', compression=ZIP_DEFLATED) as out:
        for pattern in SOURCES:
            for p in sorted(ROOT.glob(pattern)):
                if not p.is_file() or p.is_symlink():
                    raise ValueError(p)
                name = p.relative_to(ROOT).as_posix()
                out.write(p, name)
                if name in ('LICENSE', 'THIRD_PARTY.md') or name.startswith('licenses/'):
                    notice(p, name)

        import tomllib
        lock = tomllib.loads((ROOT/"Cargo.lock").read_text(encoding="utf8"))
        hashes = {(r["name"], r["version"]): r.get("checksum") for r in lock["package"]}
        packages = []
        for pkg in metadata['packages']:
            loc = Path(pkg['manifest_path']).parent
            src = pkg['source'] or ''
            name = pkg['name']+'-'+pkg['version']
            packages.append(name+'   '+pkg['license']+'   '+(pkg['repository'] or src))
            if src.startswith('registry+'):
                archive = loc.parents[2]/'cache'/loc.parent.name/(name+'.crate')
                if hashlib.sha256(archive.read_bytes()).hexdigest() != hashes[pkg['name'],pkg['version']]:
                    raise ValueError('Unexpected crate contents for '+name)
                out.write(archive, 'upstream/crates/'+archive.name)
                for f in sorted(loc.iterdir()):
                    if f.is_file() and f.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'COPYRIGHT')):
                        notice(f, name+' / '+f.name)
            elif src.startswith('git+'):
                # Keep the source and fonts used to build the two modules.
                # No upstream game examples, build outputs or .git directories.
                prefix = 'upstream/'+src.split('#')[-1]+'/'
                for pattern in ['Cargo.toml', 'build.rs', 'src/**/*', 'fonts/*', 'tools/**/*']:
                    for f in sorted(loc.glob(pattern)):
                        if f.is_file() and not f.is_symlink() and f.suffix.lower() not in ('.exe','.dll','.gmk','.gm81','.bin'):
                            out.write(f, prefix+loc.name+'/'+f.relative_to(loc).as_posix())
                if pkg['name']=='instance-runner':
                    out.write(loc.parent.parent/'Cargo.toml',prefix+'Cargo.toml')
        notes.insert(1, 'Rust packages for the WebAssembly target\n\n'+'\n'.join(sorted(packages)))
    (SITE/'notices.txt').write_text(('\n\n'+'-'*72+'\n\n').join(notes)+'\n',encoding='utf-8')


def publish(page):
    SITE.mkdir(parents=True, exist_ok=True)
    if any(f.name not in PUBLIC or f.is_symlink() for f in SITE.iterdir()):
        raise ValueError('Unexpected deploy files. Use an empty dist/site directory.')
    if 'const demo=null;' not in page or 'const site=true;' not in page or '@@' in page.replace('@@NAME@@','').replace('@@PROJECT@@',''):
        raise ValueError('Incomplete or private website build')
    for module in ('player','recover'):
        compiled = (ROOT/'target/bind'/f'{module}_bg.wasm').read_bytes()
        if any(str(p).encode() in compiled for p in (Path.home(), ROOT)):
            raise ValueError('Build paths found in compiled module')
    (SITE/'index.html').write_bytes(page.encode())
    version = hashlib.sha256(page.encode()).hexdigest()[:20]
    sw = (ROOT/'web/sw.js').read_text(encoding='utf8')
    (SITE/'sw.js').write_text(sw.replace('@@VERSION@@',version),encoding='utf8')
    bundle()
    print('Website', version, SITE)
