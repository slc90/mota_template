#![cfg_attr(windows, windows_subsystem = "windows")]
use project04::{archive, project::Book, style, survey};
fn main() {
    let result = if std::env::args_os().any(|s| s == "--batch") {
        batch()
    } else {
        project04::app::launch(true)
    };
    if let Err(e) = result {
        project04::app::log_error(&e);
        std::process::exit(1)
    }
}
fn batch() -> Result<(), String> {
    let book = Book::load()?;
    let level = std::env::args()
        .find_map(|s| s.strip_prefix("--budget=")?.parse::<usize>().ok())
        .unwrap_or(1)
        .min(2);
    for m in &book.scenes {
        let r = survey::run(m, survey::limits(level));
        println!(
            "{} {:?} exp={} steps={} states={} goals={} front={} diverse={} violations={} cycles={}",
            m.id,
            r.stats.stop,
            r.stats.expansions,
            r.stats.steps,
            r.stats.states,
            r.stats.goals,
            r.frontier.len(),
            r.diverse.len(),
            r.stats.violations,
            r.stats.suspected_cycles
        );
        for x in &r.frontier {
            println!("{:?} {}", x.metrics, style::tags(x.behavior))
        }
        archive::save(m, &r, &book.home.join("explorations"))?;
    }
    Ok(())
}
