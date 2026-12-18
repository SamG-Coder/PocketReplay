use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let input = PathBuf::from(
        args.next()
            .ok_or("usage: recover <game.exe> <output directory>")?,
    );
    let out = PathBuf::from(args.next().ok_or("missing output directory")?);
    let mut result = recover::recover(fs::read(&input)?)?;
    let report: serde_json::Value = serde_json::from_str(&result.report())?;
    let name = out.join(input.file_name().ok_or("invalid file name")?);
    fs::create_dir_all(&out)?;
    fs::write(
        name.with_extension(report["ext"].as_str().unwrap()),
        result.take_project(),
    )?;
    fs::write(
        name.with_extension("json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!("{}", result.report());
    Ok(())
}
