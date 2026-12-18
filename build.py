"""Produce all-in-one offline converter and player HTML. No npm runtime."""
import argparse
import base64
import gzip
import json
import hashlib
import shutil
import re
from pathlib import Path
import subprocess
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent
WEB = ROOT / 'web'
BIND = ROOT / 'target' / 'bind'
DIST = ROOT / 'dist'

def read(path):
    return path.read_text(encoding='utf-8')

def b64(data):
    return base64.b64encode(data).decode('ascii')

def packed(name):
    return b64(gzip.compress((BIND/f'{name}_bg.wasm').read_bytes(),mtime=0))

def legacy_vm():
    """Apply the browser's missing-owner fallback to a build-local copy of GML."""
    metadata=json.loads(subprocess.check_output(
        ['cargo','metadata','--format-version','1','--locked','--filter-platform','wasm32-unknown-unknown'],cwd=ROOT))
    package,=[p for p in metadata['packages'] if p['name']=='gml']
    crate=Path(package['manifest_path']).parent
    local=ROOT/'target'/'browser-gml'
    local.mkdir(exist_ok=True,parents=True)
    # A path override keeps Cargo.lock and the shared git checkout untouched.
    manifest=read(crate/'Cargo.toml')
    for key in ('version','edition','license'):
        manifest=manifest.replace(f'{key}.workspace = true',f'{key} = "{package[key]}"')
    manifest+='\n[workspace]\n'
    if not (local/'Cargo.toml').exists() or read(local/'Cargo.toml')!=manifest:
        (local/'Cargo.toml').write_text(manifest,encoding='utf8')
    shutil.copytree(crate/'src',local/'src',dirs_exist_ok=True,ignore=shutil.ignore_patterns('interp.rs','parser.rs','compile.rs','generated.rs'))
    # Append a browser builtin without changing any of the pinned IDs.
    table=read(crate/'src/builtins/generated.rs')
    end=table.index('];',table.index('pub static FUNCTIONS:'))
    table=table[:end]+'''    FunctionInfo { name:"pr_resource_toggle", min_args:2, max_args:2, variadic:false, chapter:"406" },
    FunctionInfo { name:"sound_frequency", min_args:2, max_args:2, variadic:false, chapter:"406" },
'''+table[end:]
    # A classic image_single write can freeze animation on a subimage or
    # restore playback. A simple alias to image_index cannot express that.
    end=table.index('];',table.index('pub static VARIABLES:'))
    table=table[:end]+'''    VariableInfo { name:"pr_classic_single", scope:VarScope::Instance, readonly:false, array:None },
    VariableInfo { name:"pr_classic_timeline", scope:VarScope::Instance, readonly:false, array:None },
'''+table[end:]
    marker='    pub const DISPLAY_AA: VariableId = VariableId(160);'
    if table.count(marker)!=1:raise RuntimeError('Review legacy image variable ID')
    table=table.replace(marker,marker+'''
    pub const CLASSIC_SINGLE: VariableId = VariableId(161);
    pub const CLASSIC_TIMELINE: VariableId = VariableId(162);''')
    dst=local/'src/builtins/generated.rs'
    if not dst.exists() or read(dst)!=table:dst.write_text(table,encoding='utf8')
    # Early runners accept grouped lvalues, e.g. (global.arr[i])=k.
    # Strip only outer grouping here so function results remain read-only.
    parser=read(crate/'src/parser.rs').replace('let target = self.postfix()?;',"""let mut target = self.postfix()?;
        while let ExprKind::Paren(inner) = target.kind { target = *inner; }""")
    # Older projects use Pascal-style while (...) do and with (...) do.
    # A trailing until still belongs to a real do-until body.
    for kind in ('While','With'):
        old=f'StmtKind::{kind}(c, Box::new(self.statement()?))'
        if parser.count(old)!=1:raise RuntimeError('Review legacy do syntax')
        parser=parser.replace(old,"""let start=self.span();
                let has_do=self.eat(&Tok::Do);
                let mut body=self.statement()?;
                if has_do {
                    if self.peek()==&Tok::Semi && self.peek_at(1)==&Tok::Until { self.bump(); }
                    if self.eat(&Tok::Until) {
                        body=Stmt { kind:StmtKind::DoUntil(Box::new(body),self.expr()?),span:start };
                    }
                }
                StmtKind::"""+kind+"""(c, Box::new(body))""")
    # Old menu scripts often use hundreds of flat else-if choices. Parse
    # the list iteratively, retaining a limit on the resulting AST depth.
    parser=parser.replace('    depth: u32,','    depth: u32,\n    chained: u32,')
    parser=parser.replace('            depth: 0,','            depth: 0,\n            chained: 0,')
    parser=parser.replace('self.depth > MAX_DEPTH {','self.depth > MAX_DEPTH || self.depth + self.chained > 256 {')
    start=parser.index('            Tok::If => {')
    end=parser.index('            Tok::Repeat => {',start)
    parser=parser[:start]+'''            Tok::If => {
                let mut arms = Vec::new();
                let mut tail = loop {
                    let at = self.span();
                    self.bump();
                    let c = self.expr()?;
                    self.eat(&Tok::Then);
                    arms.push((at, c, Box::new(self.statement()?)));
                    if self.peek()==&Tok::Semi && self.peek_at(1)==&Tok::Else { self.bump(); }
                    if !self.eat(&Tok::Else) { break None; }
                    if self.peek()!=&Tok::If { break Some(Box::new(self.statement()?)); }
                    self.chained += 1;
                };
                self.chained -= arms.len() as u32 - 1;
                loop {
                    let (span, c, t) = arms.pop().unwrap();
                    let kind = StmtKind::If(c, t, tail);
                    if arms.is_empty() { break kind; }
                    tail = Some(Box::new(Stmt { span, kind }));
                }
            }
'''+parser[end:]
    dest=local/'src/parser.rs'
    if not dest.exists() or read(dest)!=parser:
        dest.write_text(parser,encoding='utf8')
    # GM6 / GM7 gradient creation had an extra preload flag. The backend
    # already creates the texture immediately. Still evaluate the argument.
    override(crate,local,'src/compile.rs','cargs.len() > info.max_args as usize',
        '(cargs.len() > info.max_args as usize && !(name=="background_create_gradient" && cargs.len()==6) && !(name=="background_create_color" && cargs.len()==4))')
    interp=local/'src/interp.rs'
    code=read(crate/'src/interp.rs')
    start=code.index('    fn read_field(')
    marker='            FieldName::Builtin(b) => {'
    at=code.index(marker,start,code.index('    fn assign(',start))
    # Previous match arms already cover globals and arguments. Only object
    # reads and noone (e.g. an empty instance_nearest query) are affected.
    # Never substitute self, other, stale instance IDs, or assignments.
    patch="""            _ if self.settings.uninitialized_as_zero
                && (o == special::NOONE ||
                    ((0..special::FIRST_INSTANCE_ID).contains(&o)
                      && h.first_instance(o).is_none())) => Ok(Value::Real(0.0)),
"""
    patched=code[:at]+patch+code[at:]
    # A blocking GML loop prevents even the Close button from receiving
    # input in a browser. Sample the clock on long loops only. This also
    # guards loops with an empty body, including repeat and do-until.
    for name,head,location in (
        ('exec_repeat','while k < n {','pos'),
        ('exec_while','while self.cond(h, f, c)? {','ex_pos(c)'),
        ('exec_do','loop {','ex_pos(c)'),
        ('exec_for','while self.cond(h, f, c)? {','ex_pos(c)'),
    ):
        start=patched.index('    fn '+name+'(')
        at=patched.index(head,start,patched.index('\n    }',start))
        patched=patched[:at]+"""let mut iterations=0u32;
        let mut deadline=None;
        """+head+"""
            iterations+=1;
            if iterations%128==0 {
                let now=js_sys::Date::now();
                if now > *deadline.get_or_insert(now+4000.) {
                    return self.fail(f, """+location+""", "GML loop took too long to finish in the browser");
                }
            }"""+patched[at+len(head):]
    if not interp.exists() or read(interp)!=patched:
        interp.write_text(patched,encoding='utf8')
    browser_runner(metadata)
    return 'paths = ["target/browser-gml","target/browser-runner","target/browser-audio"]'

def override(crate,local,path,old,new):
    code=read(crate/path)
    if code.count(old)!=1:raise RuntimeError(f'Review browser compatibility patch for {path}')
    code=code.replace(old,new)
    dest=local/path
    if not dest.exists() or read(dest)!=code:
        dest.write_text(code,encoding='utf8')

def browser_runner(metadata):
    """Keep the pinned upstream checkout untouched. Patch generated mesh UVs
    before submission so readbacks and the GPU use identical coordinates."""
    package,=[p for p in metadata['packages'] if p['name']=='instance-runner']
    crate=Path(package['manifest_path']).parent
    local=ROOT/'target'/'browser-runner'
    local.mkdir(exist_ok=True,parents=True)
    def update(path,content):
        if not path.exists() or read(path)!=content:
            path.write_text(content,encoding='utf8')
    manifest=read(crate/'Cargo.toml')
    for key in ('version','edition','license'):
        manifest=manifest.replace(f'{key}.workspace = true',f'{key} = "{package[key]}"')
    git=package['source'].split('?')[0].removeprefix('git+')
    rev=package['source'].split('#')[1]
    manifest=re.sub(r'path = "\.\./[\w-]+"',f'git = "{git}", rev = "{rev}"',manifest)
    update(local/'Cargo.toml',manifest+'\n[workspace]\n')
    for folder in ['src','fonts']:
        skip={crate/'src':['d3d.rs','game.rs','room.rs','host.rs','vfs.rs','action_lib.rs','render.rs','events.rs'],crate/'src/builtins':['motion.rs','files.rs','sound.rs','draw.rs'],crate/'src/ext':['dll_web.rs']}
        shutil.copytree(crate/folder,local/folder,dirs_exist_ok=True,
            ignore=lambda path,names:skip.get(Path(path),[]))
    # Classic sample frequency is a fraction of 100 kHz. Apply it to
    # existing PCM voices and future starts, retaining each source rate.
    audio,=[p for p in metadata['packages'] if p['name']=='instance-audio']
    source=Path(audio['manifest_path']).parent
    dest=ROOT/'target'/'browser-audio'
    shutil.copytree(source/'src',dest/'src',dirs_exist_ok=True,ignore=shutil.ignore_patterns('voice.rs','lib.rs'))
    manifest=read(source/'Cargo.toml')
    for key in ('version','edition','license'):
        manifest=manifest.replace(f'{key}.workspace = true',f'{key} = "{audio[key]}"')
    manifest=re.sub(r'path = "\.\./[\w-]+"',f'git = "{git}", rev = "{rev}"',manifest)
    update(dest/'Cargo.toml',manifest+'\n[workspace]\n')
    voice=read(source/'src/voice.rs')
    for old,new in [
        ('pub struct SoundParams {','pub struct SoundParams {\n    pub playback_hz: f64,'),
        ('p: Mutex::new(SoundParams {','p: Mutex::new(SoundParams {\n                playback_hz: 0.,'),
        ('self.doppler = m.doppler;', '''self.doppler = m.doppler;
        if p.playback_hz > 0. {
            self.doppler *= (p.playback_hz / self.rate.max(1) as f64).clamp(0.01, 16.);
        }''')]:
        if voice.count(old)!=1:raise RuntimeError('Review browser playback rate')
        voice=voice.replace(old,new)
    update(dest/'src/voice.rs',voice)
    marker='    pub fn set_volume(&mut self, idx: i32, res: &SoundRes, v: f64) {'
    override(source,dest,'src/lib.rs',marker,'''    pub fn set_frequency(&mut self, idx: i32, res: &SoundRes, hz: f64) {
        self.ctl(idx, res).p.lock().unwrap().playback_hz = hz;
    }
'''+marker)
    marker='    l.push(("sound_volume", |g, _, _, a| {'
    override(crate,local,'src/builtins/sound.rs',marker,'''    l.push(("sound_frequency", |g, _, _, a| {
        with_sound(g, a, |au, i, res, a| {
            au.set_frequency(i, res, 100000. * a.r(1)?.clamp(0., 1.));
            Ok(())
        })
    }));
'''+marker)
    # Sprite text needs the same width constraint for measurement and
    # rendering. Retain the spaces used by fixed-width legacy menus.
    render=read(crate/'src/render.rs')
    start=render.index('    fn sprite_text_lines(')
    end=render.index('    /// `string_width_ext`',start)
    render=render[:start]+"""    fn sprite_text_lines(&self, s:&[u8], sf:(i32,i32,bool,i32), limit:f64) -> Vec<(Vec<char>,f64)> {
        let mut out=Vec::new();
        for line in split_lines(s) {
            let mut pen=0.;
            let mut start=0;
            let mut last_space=None;
            for (i,&ch) in line.iter().enumerate() {
                let advance=self.sprite_glyph(sf,ch).0;
                if ch==' ' { last_space=Some((i,pen,advance)); }
                pen+=advance;
                if limit>0. && pen>limit {
                    if let Some((end,width,space))=last_space.take() {
                        out.push((line[start..end].to_vec(),width));
                        start=end+1;
                        pen-=width+space;
                    }
                }
            }
            out.push((line[start..].to_vec(),pen));
        }
        out
    }

"""+render[end:]
    if render.count('self.sprite_text_lines(s, sf)')!=2:raise RuntimeError('Review sprite font layout')
    update(local/'src/render.rs',render.replace('self.sprite_text_lines(s, sf)','self.sprite_text_lines(s, sf, w)'))
    # A room creation program has a variable scope independent of global
    # variables and room instances. Drop the table even on script errors.
    game=read(crate/'src/game.rs')
    # Project source is decoded to Rust UTF-8, but GML strings are byte
    # strings. Restore the original single-byte encoding for literals.
    for field in ('c.value','s.code'):
        game=game.replace(field+'.as_bytes()', '&instance_format::text::encode_cp1252(&'+field+')')
    # A fresh browser profile has no saves. A game's Continue menu may
    # request one unconditionally. Keep the game open for a new game.
    load='if let Err(e) = crate::save::load_game(self, vm, &f) {'
    if game.count(load)!=1:raise RuntimeError('Review missing save handling')
    game=game.replace(load,'''if !crate::vfs::exists(std::path::Path::new(&f)) {
                        self.ui.message("No saved game was found in this browser.");
                    } else '''+load)
    game=game.replace('    pub temp_directory: String,','    pub creation_vars: Option<gml::VarTable>,\n    pub temp_directory: String,')
    game=game.replace('            temp_directory: crate::vfs::temp_dir()', '            creation_vars: None,\n            temp_directory: crate::vfs::temp_dir()')
    # Window titles can override the displayed text without changing the
    # room caption, which may carry a numeric level or persistent chest ID.
    game=game.replace('let mut s = self.rs.caption.clone();','let mut s = if self.window_caption.is_empty(){ self.rs.caption.clone() }else{ self.window_caption.clone() };')
    draw=read(crate/'src/builtins/draw.rs').replace('g.rs.caption = a.s(0)?;', 'g.window_caption = a.s(0)?;')
    update(local/'src/builtins/draw.rs',draw)
    update(local/'src/game.rs',game)
    # A sprite-less controller may draw its own loading screen and use
    # Animation End to advance. Only tick a virtual frame for listeners.
    events=read(crate/'src/events.rs')
    marker='let n = n as f64;\n            if n == 0.0 {'
    if events.count(marker)!=1:raise RuntimeError('Review animation end handling')
    events=events.replace(marker,'''let obj=self.instances[k-1].object_index;
            let virtual_frame=spr<0 && obj>=0 && anim_end.as_ref()
                .and_then(|m|m.get(obj as usize)).copied().unwrap_or(false);
            let n = if virtual_frame { 1. } else { n as f64 };
            if n == 0.0 {''')
    update(local/'src/events.rs',events)
    host=read(crate/'src/host.rs')
    # A projectile may destroy itself mid-loop, then create an effect
    # inside "with". Keep its direction readable via "other" for the
    # remainder of the event. Stale IDs are still invalid after purge.
    guard='if inst != ctx.self_id && self.inst(inst).map(|i| i.destroyed)'
    if host.count(guard)!=1:raise RuntimeError('Review event owner lifetime')
    host=host.replace(guard,guard.replace('&&','&& inst != ctx.other_id &&'))
    for marker,extra in [
        ('fn instance_vars(&mut self, id: i32) -> Option<&mut VarTable> {',
         'if id == gml::special::NOONE {return self.creation_vars.as_mut();}'),
        ('v::IMAGE_INDEX => Value::Real(i.image_index),',
         'v::CLASSIC_SINGLE => Value::Real(if i.image_speed == 0. { i.image_index } else { -1. }),'),
        ('v::TIMELINE_INDEX => Value::Real(i.timeline_index as f64),',
         'v::CLASSIC_TIMELINE => Value::Real(i.timeline_index as f64),'),
        ('v::TIMELINE_INDEX => i.timeline_index = gml::to_int(real(var, &x)?) as i32,',
         '''v::CLASSIC_TIMELINE => {
                i.timeline_index = gml::to_int(real(var, &x)?) as i32;
                i.timeline_running = i.timeline_index >= 0;
            },'''),
        ('v::IMAGE_INDEX => i.image_index = real(var, &x)?,',
         '''v::CLASSIC_SINGLE => {
                let frame = real(var, &x)?;
                if frame < 0. { i.image_speed=1.; }
                else { i.image_speed=0.; i.image_index=frame; }
            },''')]:
        if host.count(marker)!=1:raise RuntimeError('Review browser variable access')
        host=host.replace(marker,marker+'\n            '+extra)
    host=host.replace('self.rs.caption = string(var, &x)?;', 'self.rs.caption = string(var, &x)?; self.window_caption.clear();')
    update(local/'src/host.rs',host)
    room_call='let r = vm.run(self, &p, Ctx::new(gml::special::NOONE, gml::special::NOONE), &[]);'
    room=read(crate/'src/room.rs')
    if room.count(room_call)!=1:raise RuntimeError('Review room creation context')
    room=room.replace(room_call,
        "let old_vars = self.creation_vars.replace(gml::VarTable::new());\n                "+room_call+
        "\n                self.creation_vars=old_vars;")
    # Exactly fitting views have no travel along that axis. Avoid wrapping
    # the background past the room boundary as the character moves.
    for axis in ('w','h'):
        guard=f'if r{axis} > vs.{axis}view {{'
        if room.count(guard)!=1:raise RuntimeError('Review camera bounds')
        room=room.replace(guard,guard.replace(' > ', ' >= '))
    room=room.replace('self.rs = ', 'self.window_caption.clear(); self.rs = ')
    update(local/'src/room.rs',room)
    # Mounting included game files must not consume the browser's small
    # save quota. The original bytes are already in the downloaded game.
    marker='    fn put(p: &Path, d: Vec<u8>) {'
    override(crate,local,'src/vfs.rs',marker,"""    // Only operate on the mounted copy. Temporary transforms must never
    // mark a game resource for persistence to browser storage.
    pub fn toggle_resource(path:&std::path::Path, mask:&[u8])->bool {
        let k=key(path);
        if mask.is_empty() || ![".ogg",".bmp",".wav",".wlv"].iter().any(|ext| k.ends_with(ext)) {return false}
        STORE.with(|s| {
            let mut store=s.borrow_mut();
            let Some((_,bytes))=store.files.get_mut(&k) else {return false};
            for (b,m) in bytes.iter_mut().zip(mask.iter().cycle()) {
                let other=*b ^ *m;
                if !matches!(*b,0|32) && !matches!(other,0|32) { *b=other; }
            }
            true
        })
    }
    pub fn finish_mount() {
        STORE.with(|s| s.borrow_mut().dirty.clear());
    }
"""+marker)
    end_mount='    }\n\n    fn included(&self, name: &str)'
    files=read(crate/'src/builtins/files.rs')
    if files.count(end_mount)!=1:raise RuntimeError('Review VFS mount')
    files=files.replace(end_mount,'        #[cfg(target_arch = "wasm32")]\n        crate::vfs::finish_mount();\n'+end_mount)
    # On WASM, Path::parent only recognises forward slashes. Normalise
    # Windows wildcard paths before extracting the directory and pattern.
    files=files.replace('let p = g.resolve_path(&mask);',r'''let p = g.resolve_path(&mask.replace('\\',"/"));''')
    marker='    l.push(("file_bin_open", |g, _, _, a| {'
    files=files.replace(marker,'''    l.push(("pr_resource_toggle", |g, _, _, a| {
        let p=g.resolve_path(&a.s(0)?);
        let mask=instance_format::text::encode_cp1252(&a.s(1)?);
        r(if crate::vfs::toggle_resource(&p,&mask) {1.}else{0.})
    }));
'''+marker)
    update(local/'src/builtins/files.rs',files)
    # Legacy Change Instance DnD selects the current type in many Step
    # events. Recreating the same object queues another copy of this very
    # handler in the current broadcast and can exhaust the browser.
    change='g.change_instance(vm, c.self_id, int(a, 0), int(a, 1) == 1)?;'
    override(crate,local,'src/action_lib.rs',change,
        """if g.inst(c.self_id).is_some_and(|i|i.object_index != int(a,0)) {
            """+change+"""
        }""")
    # Only bridge a numeric, fixed set of constraint operations. The
    # upstream WebAssembly DLL loader stays disabled.
    dll=read(crate/'src/ext/dll_web.rs')
    dll=dll.replace('pub struct Dlls {','pub struct Dlls {\n    constraints: Constraints,\n    bodies: bodies::World,')
    marker='        Err(Error::new(format!("Unknown external function id {}.", id)))'
    if dll.count(marker)!=1:raise RuntimeError('Review browser extension bridge')
    dll=dll.replace(marker,"""        if id == 0x5053 {
            let (name,args)=_args.split_first().ok_or_else(||Error::new("Expected body operation"))?;
            let mut values=[0.;7];
            for (v,arg) in values.iter_mut().zip(args) {
                *v=arg.as_real().ok_or_else(||Error::new("Expected numeric body input"))?;
            }
            return self.bodies.dispatch(&name.to_gml_string().to_string_lossy(),values)
                .map(Value::Real).map_err(Error::new);
        }
        if id == 0x5052 {
            let (name,args)=_args.split_first().ok_or_else(||Error::new("Expected physics operation"))?;
            let mut values=[0.;5];
            for (v,arg) in values.iter_mut().zip(args) {
                *v=arg.as_real().ok_or_else(||Error::new("Expected numeric physics input"))?;
            }
            return self.constraints.dispatch(&name.to_gml_string().to_string_lossy(),values)
                .map(Value::Real).map_err(Error::new);
        }
"""+marker)
    update(local/'src/ext/constraints.rs',read(ROOT/'player/src/constraints.rs'))
    update(local/'src/ext/bodies.rs',read(ROOT/'player/src/bodies.rs'))
    update(local/'src/ext/dll_web.rs',dll+'\n#[path="constraints.rs"] mod constraints; use constraints::Constraints;\n#[path="bodies.rs"] mod bodies;\n')
    # An object can enter a non-solid blocker via x/y assignments with
    # zero speed. Resolve that overlap before testing the next velocity.
    motion=read(crate/'src/builtins/motion.rs')
    begin=motion.index('        let (x, y, hs, vs)',motion.index('pub fn move_bounce('))
    end=motion.index('        if hs == 0.0',begin)
    motion=motion[:begin]+"""        let (mut x, mut y, hs, vs) = (i.x, i.y, i.hspeed, i.vspeed);
        let inside = self.blocked(id, x, y, &mode);
        if inside {
            let i = self.inst_mut(id).unwrap();
            x = i.xprevious;
            y = i.yprevious;
            i.x = x;
            i.y = y;
        }
"""+motion[end:]
    motion=motion.replace('if !self.blocked(id, x + hs, y + vs, &mode)', 'if !inside && !self.blocked(id, x + hs, y + vs, &mode)',1)
    # The bisector of the two escape directions is a normal. Reflect
    # around its perpendicular so head-on impacts reverse the velocity.
    begin=motion.index('            // wall tangent')
    end=motion.index('            let i = self.inst_mut',begin)
    motion=motion[:begin]+"""            let newdir = dir + l - r + 180.0;
"""+motion[end:]
    update(local/'src/builtins/motion.rs',motion)
    source=read(crate/'src/d3d.rs')
    shape=source.index('pub fn shape(')
    end=source.index('\n    o\n}',shape)
    # Legacy fixed-function side faces start at v=0 at z1. Preserve the
    # requested extent (including negative / fractional repeats), cap UVs,
    # and all artist-supplied UVs on imported model vertices.
    source=source[:end]+"""
    for p in &mut o {
        if kind==14 || (matches!(kind,10..=12) && p.n[2].abs()<0.99999) {
            p.uv[1]=vr-p.uv[1];
        }
    }
"""+source[end:]
    old='emit(be, st, t, kind, &out, self.on && !self.smooth);'
    if source.count(old)!=1:
        raise RuntimeError('Check 3D mesh submission for the pinned runtime')
    source=source.replace(old,"""
        let mut state=*st;
        if t.is_some() && !state.repeat {
            state.repeat=verts.iter().any(|v|v.uv.iter().any(|&u|u < -1e-6 || u > 1.000001));
        }
        emit(be, &state, t, kind, &out, self.on && !self.smooth);
    """)
    update(local/'src/d3d.rs',source)

def build():
    BIND.mkdir(exist_ok=True, parents=True)
    # Release builds retain panic locations even with debuginfo stripped.
    # Remap local roots before embedding the WASM in shareable HTML.
    remap=['--remap-path-prefix='+str(Path.home())+'=/home/build',
           '--remap-path-prefix='+str(ROOT)+'=/workspace']
    flags='target.wasm32-unknown-unknown.rustflags='+json.dumps(remap)
    subprocess.run(['cargo','build','--config',legacy_vm(),'--config',flags,'--locked','--release','--lib','--target','wasm32-unknown-unknown'],cwd=ROOT,check=True)
    for crate in ['recover','player']:
        subprocess.run(['wasm-bindgen','--no-typescript','--target','no-modules','--out-dir',str(BIND),
                        f'target/wasm32-unknown-unknown/release/{crate}.wasm'],cwd=ROOT,check=True)

def player_template():
    glue = read(BIND/'player.js')
    # Keep game-initiated external launches and clipboard writes out of the host.
    for call,replacement in [
        ('new URL(document.currentScript.src, location.href).toString()', 'undefined'),
        ('arg0.open(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4))','null'),
        ('arg0.writeText(getStringFromWasm0(arg1, arg2))','Promise.resolve()'),
        ('new lAudioContext(arg0)','gmUI.audioContext(new lAudioContext(arg0))')
    ]:
        if glue.count(call)!=1:
            raise RuntimeError(f'Check wasm-bindgen browser bindings for {call}')
        glue=glue.replace(call,replacement)
    return (read(WEB/'player.html')
        .replace('@@LICENSE@@',read(ROOT/'licenses/Instance.txt'))
        .replace('@@GLUE@@',glue)
        .replace('@@GPU@@',read(WEB/'gpu.js'))
        .replace('@@CONTROLS@@',read(WEB/'controls.js'))
        .replace('@@CONTROL_STYLE@@',read(WEB/'controls.css'))
        .replace('@@PLAYER@@',read(WEB/'player.js'))
        .replace('@@WASM@@',packed('player')))

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--skip-build',action='store_true')
    parser.add_argument('--site',action='store_true',help='Build the download and play website in dist/site only')
    parser.add_argument('--demo',type=Path,help='Build a private handheld page with the original Falling in Style II file')
    parser.add_argument('--project',type=Path,help='also wrap a local .gmk or .gm81 next to the project')
    args=parser.parse_args()
    if args.site and (args.project or args.demo):
        parser.error('The public site cannot contain a demo or a recovered project.')
    if not args.skip_build: build()
    template=player_template()
    if args.project:
        path=args.project
        if path.suffix.lower() not in ('.gmk','.gm81'):
            raise ValueError('Expected .gmk or .gm81')
        name=quote(path.stem.replace('_',' '),safe='')
        page=template.replace('@@NAME@@',name).replace('@@PROJECT@@',b64(path.read_bytes()))
        path.with_suffix('.html').write_text(page,encoding='utf-8',newline='\n')
    if (WEB/'index.html').exists():
        worker=read(BIND/'recover.js')+'\n'+read(WEB/'worker.js').replace('@@WASM@@',packed('recover'))
        page=(read(WEB/'index.html')
            .replace('@@CSS@@',read(WEB/'style.css')+read(WEB/'controls.css'))
            .replace('@@ART@@',read(WEB/'art.js'))
            .replace('@@APP@@',read(WEB/'app.js'))
            .replace('@@SITE@@',json.dumps(args.site))
            .replace('@@CONTROLS@@',read(WEB/'controls.js'))
            .replace('@@FEED@@',read(WEB/'feed.js'))
            .replace('@@VERIFIED@@',read(WEB/'verified.json').strip())
            .replace('@@CHECKS@@',read(WEB/'checks.json').strip())
            .replace('@@GAMEPLAY@@',read(WEB/'gameplay.json').strip())
            .replace('@@WORKER@@',b64(worker.encode()))
            .replace('@@TEMPLATE@@',b64(template.encode())))
        DIST.mkdir(exist_ok=True)
        if args.site:
            from site_build import publish
            publish(page.replace('@@DEMO@@','null'))
            return
        (DIST/'index.html').write_text(page.replace('@@DEMO@@','null'),encoding='utf-8',newline='\n')
        extension=DIST/'extension'
        extension.mkdir(exist_ok=True)
        for name in ['archive.js','manifest.json']:
            (extension/name).write_text(read(WEB/name),encoding='utf-8',newline='\n')
        (extension/'player.html').write_bytes((DIST/'index.html').read_bytes())
        if args.demo:
            data=args.demo.read_bytes()
            if hashlib.sha256(data).hexdigest()!='34fc7ffeb9dee8f9e993070b70cfc90eeb6fd64139988305a67153f527797eae':
                raise ValueError('For the personal handheld page, use the original Falling in Style II executable.')
            entry=next(g for g in json.loads((ROOT/'.work/games.json').read_bytes()) if g['id']==129932)
            demo=json.dumps({'entry':entry,'bytes':b64(data)}).replace('<',r'\u003c')
            (DIST/'Handheld.html').write_text(page.replace('@@DEMO@@',demo),encoding='utf-8',newline='\n')
        print('Converter:',DIST/'index.html')

if __name__=='__main__':
    main()
