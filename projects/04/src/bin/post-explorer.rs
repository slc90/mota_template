use project04::{archive, project::Book, style, survey};
fn main() -> Result<(), String> {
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
