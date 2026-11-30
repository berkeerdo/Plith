//! Prints the connected monitors and what each stored choice resolves to.
//!
//! `cargo run -p plith-monitor --example list_monitors`

fn main() {
    let listed = plith_monitor::list();
    println!("{} monitor(s)", listed.len());
    for item in &listed {
        let (info, resolved) = plith_monitor::monitor_for(&item.entry.path);
        println!(
            "{} {:?} primary={} path={} -> {:?} {}x{} at ({}, {}) scale {} {} Hz",
            item.gdi,
            item.entry.name,
            item.entry.primary,
            item.entry.path,
            resolved,
            info.rect.width,
            info.rect.height,
            info.rect.x,
            info.rect.y,
            info.scale,
            info.hz,
        );
    }
    let (info, resolved) = plith_monitor::monitor_for(r"\\?\DISPLAY#GONE#0");
    println!(
        "gone path -> {resolved:?} {}x{}",
        info.rect.width, info.rect.height
    );
    println!("remote session: {}", plith_monitor::is_remote_session());
}
