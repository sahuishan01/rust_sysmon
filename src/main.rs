use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::io;
use sysinfo::System;
use tui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut system = System::new_all();
    loop {
        // Refresh system and process info
        system.refresh_all();

        // Calculate CPU and memory info
        let total_mem = system.total_memory();
        let used_mem = system.used_memory();
        let cpu_usage = system.global_cpu_usage();

        // Compose the system info string
        let sys_info = format!(
            "System Monitor\nCPU Usage: {:.1}%\nMemory: {} / {} MB",
            cpu_usage,
            used_mem / (1024 * 1024),
            total_mem / (1024 * 1024)
        );

        // Build process table: top 5 by CPU usage
        let mut processes: Vec<_> = system.processes().values().collect();
        processes.sort_by(|a, b| {
            b.cpu_usage()
                .partial_cmp(&a.cpu_usage())
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut proc_list = String::from("PID\tName\tCPU%\tMem MB\n");
        for process in processes.iter().take(5) {
            proc_list.push_str(&format!(
                "{:?}\t{:?}\t{:.1}\t{:?}\n",
                process.pid(),
                process.name(),
                process.cpu_usage(),
                process.memory() / (1024 * 1024)
            ));
        }

        // Draw updated UI
        terminal.draw(|f| {
            let size = f.size();
            let block = Block::default().title("RustSysMon").borders(Borders::ALL);
            f.render_widget(block, size);

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(30), Constraint::Percentage(70)].as_ref())
                .split(size);

            let paragraph = Paragraph::new(sys_info.as_ref());
            f.render_widget(paragraph, chunks[0]);

            let proc_widget = Paragraph::new(proc_list.as_ref());
            f.render_widget(proc_widget, chunks[1]);
        })?;

        // Event handling: 'q' to quit
        let mut exit = false;
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    exit = true;
                }
            }
        }
        if exit {
            break;
        }

        // Wait a bit before next refresh
        tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
    }

    // Clean up terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
