//! List selected references during local compatibility testing.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("Expected game file and search terms")?;
    let words = args.collect::<Vec<_>>();
    let mut result = recover::recover(std::fs::read(path)?)?;
    let p = instance_format::read_project(&result.take_project())?;
    for name in words.iter().filter_map(|s| s.strip_prefix("resource:")) {
        macro_rules! find {
            ($($kind:ident),*) => {$(
                for (id, value) in p.$kind.iter().enumerate() {
                    if value.as_ref().is_some_and(|r|r.name==name) {
                        println!("{} {id} {name}",stringify!($kind));
                    }
                }
            )*}
        }
        find!(
            objects,
            sprites,
            sounds,
            backgrounds,
            scripts,
            fonts,
            paths,
            timelines,
            rooms
        );
        for c in p.constants.iter().filter(|c| c.name == name) {
            println!("constant {} = {}", c.name, c.value);
        }
    }
    if std::env::var_os("GM_FILE_INFO").is_some() {
        for f in &p.included_files {
            println!(
                "{} mount {} bytes {}",
                f.file_name,
                f.export_kind,
                f.data.as_ref().map_or(0, Vec::len)
            );
        }
    }
    for (id, s) in p
        .sprites
        .iter()
        .enumerate()
        .filter_map(|(i, s)| Some((i, s.as_ref()?)))
    {
        if words.contains(&format!("sprite:{id}")) || words.contains(&format!("sprite:{}", s.name))
        {
            println!(
                "{id} {} size {:?} origin {},{} mode {} bbox {},{} -> {},{} shape {}",
                s.name,
                s.frames.first().map(|f| (f.width, f.height)),
                s.origin_x,
                s.origin_y,
                s.bbox_mode,
                s.bbox_left,
                s.bbox_top,
                s.bbox_right,
                s.bbox_bottom,
                s.collision_shape
            );
        }
    }
    if std::env::var_os("GM_ROOM_INFO").is_some() {
        println!(
            "Uninitialized variables default to zero: {}",
            p.settings.treat_uninitialized_as_zero
        );
        for &id in &p.room_order {
            let room = p.rooms[id as usize].as_ref().unwrap();
            for i in &room.instances {
                let Some(obj) = p.objects.get(i.object as usize).and_then(Option::as_ref) else {
                    continue;
                };
                if words.contains(&obj.name) {
                    println!("{} contains {} at {},{}", room.name, obj.name, i.x, i.y);
                }
            }
            if !p.room_order.iter().take(2).any(|i| *i == id)
                && !words.contains(&format!("room:{id}"))
            {
                continue;
            }
            println!(
                "{} room {}: {}",
                id,
                room.name,
                room.creation_code.chars().take(550).collect::<String>()
            );
        }
        for (index, o) in p
            .objects
            .iter()
            .enumerate()
            .filter_map(|(i, o)| Some((i, o.as_ref()?)))
        {
            if words.contains(&o.name)
                || words.contains(&index.to_string())
                || o.events.iter().any(|e| {
                    e.actions.iter().any(|a| {
                        a.args
                            .first()
                            .is_some_and(|v| words.contains(&format!("{}:{v}", a.function_name)))
                    })
                })
            {
                println!(
                    "Object {index} {} parent {} solid {}",
                    o.name, o.parent, o.solid
                );
                for e in &o.events {
                    for a in &e.actions {
                        println!(
                            "{}:{} {}.{} to{} k{} {}{}f{}:{} {:?} {:?}",
                            e.event_type,
                            e.number,
                            a.library_id,
                            a.action_id,
                            a.applies_to,
                            a.kind,
                            if a.negate { "!" } else { "" },
                            if a.relative { "+" } else { "" },
                            a.exe_type,
                            a.function_name,
                            a.code.chars().take(400).collect::<String>(),
                            a.args.join(",").chars().take(820).collect::<String>()
                        );
                    }
                }
            }
        }
    }
    let width = if std::env::var_os("GM_FULL_LINES").is_some() {
        16384
    } else {
        170
    };
    let mut seen = std::collections::HashSet::new();
    let mut print = |code: &str| {
        for line in code.lines() {
            if words.iter().any(|w| line.contains(w)) && seen.insert(line.to_string()) {
                println!("{}", line.chars().take(width).collect::<String>())
            }
        }
    };
    for (id, s) in p
        .scripts
        .iter()
        .enumerate()
        .filter_map(|(i, s)| Some((i, s.as_ref()?)))
    {
        if words.contains(&s.name) || words.contains(&format!("script:{id}")) {
            for (i, line) in s.code.lines().enumerate() {
                println!("script {} {}: {}", s.name, i + 1, line);
            }
        }
        print(&s.code);
    }
    for o in p.objects.iter().flatten() {
        for e in &o.events {
            for a in &e.actions {
                print(&a.code);
                for x in &a.args {
                    print(x);
                }
            }
        }
    }
    for r in p.rooms.iter().flatten() {
        print(&r.creation_code);
    }
    Ok(())
}
