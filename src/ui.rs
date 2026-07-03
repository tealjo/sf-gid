use crate::app::{App, Tab};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Tabs, Wrap},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // tab bar
            Constraint::Min(0),    // main content
            Constraint::Length(1), // status bar
        ])
        .split(frame.area());

    draw_tabs(frame, app, chunks[0]);
    draw_content(frame, app, chunks[1]);
    draw_statusbar(frame, app, chunks[2]);
}

fn draw_tabs(frame: &mut Frame, app: &mut App, area: Rect) {
    let titles = vec!["[1] Commits", "[2] Branches", "[3] Status", "[4] Diff"];
    let selected = match app.active_tab {
        Tab::Commits => 0,
        Tab::Branches => 1,
        Tab::Status => 2,
        Tab::Diff => 3,
    };

    let tabs = Tabs::new(titles)
        .select(selected)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("SF git dashboard"),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .style(Style::default().fg(Color::White));

    frame.render_widget(tabs, area);
}

fn draw_content(frame: &mut Frame, app: &mut App, area: Rect) {
    match app.active_tab {
        Tab::Commits => draw_commits(frame, app, area),
        Tab::Branches => draw_branches(frame, app, area),
        Tab::Status => draw_status(frame, app, area),
        Tab::Diff => draw_diff(frame, app, area),
    }
}

fn draw_commits(frame: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = app
        .commits
        .iter()
        .map(|c| {
            let line = Line::from(vec![
                Span::styled(&c.hash, Style::default().fg(Color::Yellow)),
                Span::raw(" "),
                Span::styled(&c.author, Style::default().fg(Color::Cyan)),
                Span::raw(" "),
                Span::raw(&c.message),
                Span::raw(" "),
                Span::raw(&c.time),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Commits (Enter for diff) "),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    frame.render_stateful_widget(list, area, &mut app.commit_list_state);
}

fn draw_branches(frame: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = app
        .branches
        .iter()
        .map(|b| {
            let is_current = b == &app.current_branch;
            let style = if is_current {
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let prefix = if is_current { "* " } else { " " };
            ListItem::new(Line::from(Span::styled(format!("{}{}", prefix, b), style)))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Branches "))
        .highlight_style(Style::default().bg(Color::DarkGray));

    frame.render_stateful_widget(list, area, &mut app.branch_list_state);
}

fn draw_status(frame: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = app
        .file_statuses
        .iter()
        .map(|f| {
            let color = match f.status.as_str() {
                "M" => Color::Yellow,
                "A" => Color::Green,
                "D" => Color::Red,
                _ => Color::Gray,
            };

            let line = Line::from(vec![
                Span::styled(format!("[{}] ", f.status), Style::default().fg(color)),
                Span::raw(&f.path),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Working Tree Status "),
        )
        .highlight_style(Style::default().bg(Color::DarkGray));

    frame.render_stateful_widget(list, area, &mut app.status_list_state);
}

fn draw_diff(frame: &mut Frame, app: &mut App, area: Rect) {
    let content: Vec<Line> = app
        .diff_content
        .iter()
        .map(|line| {
            let style = if line.starts_with('+') {
                Style::default().fg(Color::Green)
            } else if line.starts_with('-') {
                Style::default().fg(Color::Red)
            } else if line.starts_with('@') {
                Style::default().fg(Color::Cyan)
            } else {
                Style::default()
            };
            Line::from(Span::styled(line.clone(), style))
        })
        .collect();

    let para = Paragraph::new(content)
        .block(Block::default().borders(Borders::ALL).title(" Diff "))
        .wrap(Wrap { trim: false })
        .scroll((app.diff_scroll, 0));

    frame.render_widget(para, area);
}

fn draw_statusbar(frame: &mut Frame, app: &mut App, area: Rect) {
    let msg = if let Some(err) = &app.error_message {
        Span::styled(format!(" ✗ {}", err), Style::default().fg(Color::Red))
    } else if app.is_loading {
        Span::styled(" Loading...", Style::default().fg(Color::Yellow))
    } else {
        Span::styled(
            " q: quit j/k: navigate r: refresh Enter: view diff",
            Style::default().fg(Color::DarkGray),
        )
    };

    frame.render_widget(Paragraph::new(Line::from(msg)), area);
}
