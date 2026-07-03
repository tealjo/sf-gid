// use clap::ValueEnum;
use crate::time_util;
use crossterm::event::{KeyCode, KeyEvent};
use git2::{BranchType, Reference, Repository, Revwalk};
use ratatui::widgets::ListState;
use tokio::task;

#[derive(Debug, Clone, PartialEq)]
pub enum Tab {
    Commits,
    Branches,
    Status,
    Diff,
}

#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub hash: String,
    pub message: String,
    pub author: String,
    pub time: String,
}

#[derive(Debug, Clone)]
pub struct FileStatus {
    pub path: String,
    pub status: String, // "M", "A", "D", "??" etc.
}

pub struct App {
    pub running: bool,
    pub active_tab: Tab,
    pub repo_path: String,

    // Commits tab
    pub commits: Vec<CommitInfo>,
    pub commit_list_state: ListState,

    // Branches tab
    pub branches: Vec<String>,
    pub current_branch: String,
    pub branch_list_state: ListState,

    // Status tab
    pub file_statuses: Vec<FileStatus>,
    pub status_list_state: ListState,

    // Diff tab
    pub diff_content: Vec<String>,
    pub diff_scroll: u16,

    // UI state,
    pub error_message: Option<String>,
    pub is_loading: bool,
}

impl App {
    pub async fn new(
        repo_path: &str,
        initial_view: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let active_tab = match initial_view {
            "brances" => Tab::Branches,
            "status" => Tab::Status,
            "diff" => Tab::Diff,
            _ => Tab::Commits,
        };

        let mut app = Self {
            running: true,
            active_tab,
            repo_path: repo_path.to_string(),
            commits: vec![],
            commit_list_state: ListState::default(),
            branches: vec![],
            current_branch: String::new(),
            branch_list_state: ListState::default(),
            file_statuses: vec![],
            status_list_state: ListState::default(),
            diff_content: vec![],
            diff_scroll: 0,
            error_message: None,
            is_loading: false,
        };

        app.load_initial_data().await;
        Ok(app)
    }

    // Load all data for current tab
    async fn load_initial_data(&mut self) {
        self.load_commits().await;
        self.load_branches().await;
        self.load_status().await;
    }

    pub async fn load_commits(&mut self) {
        let path = self.repo_path.clone();
        self.is_loading = true;

        let result = task::spawn_blocking(move || {
            let repo: Repository = Repository::open(&path)?;
            let mut revwalk: Revwalk = repo.revwalk()?;
            revwalk.push_head()?;
            revwalk.set_sorting(git2::Sort::TIME)?;

            let commits: Vec<CommitInfo> = revwalk
                .take(100) // last 100 commits
                .filter_map(|oid| oid.ok())
                .filter_map(|oid| repo.find_commit(oid).ok())
                .map(|commit| {
                    let hash = commit.id().to_string()[..7].to_string();
                    let message = commit.summary().ok().flatten().unwrap_or("").to_string();
                    let author = commit.author().name().unwrap_or("Unknown").to_string();
                    let time = time_util::format_time(commit.time()); //commit.time().seconds().to_string();
                    CommitInfo {
                        hash,
                        message,
                        author,
                        time,
                    }
                })
                .collect();

            Ok::<_, git2::Error>(commits)
        })
        .await;

        self.is_loading = false;
        match result {
            Ok(Ok(commits)) => {
                self.commits = commits;
                self.commit_list_state.select(Some(0));
            }
            Ok(Err(e)) => self.error_message = Some(e.message().to_string()),
            Err(e) => self.error_message = Some(e.to_string()),
        }
    }

    pub async fn load_branches(&mut self) {
        let path = self.repo_path.clone();

        let result = task::spawn_blocking(move || {
            let repo: Repository = Repository::open(&path)?;
            let head: Reference = repo.head()?;
            let current = head.shorthand().unwrap_or("HEAD").to_string();

            let branches: Vec<String> = repo
                .branches(Some(BranchType::Local))?
                .filter_map(|b| b.ok())
                .filter_map(|(b, _)| b.name().ok().flatten().map(|n| n.to_string()))
                .collect();

            Ok::<_, git2::Error>((branches, current))
        })
        .await;

        if let Ok(Ok((branches, current))) = result {
            self.branches = branches;
            self.current_branch = current;
            self.branch_list_state.select(Some(0));
        }
    }

    pub async fn load_status(&mut self) {
        let path = self.repo_path.clone();

        let result = task::spawn_blocking(move || {
            let repo: Repository = Repository::open(&path)?;
            let statuses: git2::Statuses = repo.statuses(None)?;

            let files: Vec<FileStatus> = statuses
                .iter()
                .map(|entry| {
                    let status = entry.status();
                    let label = if status.is_index_modified() || status.is_wt_modified() {
                        "M"
                    } else if status.is_index_new() || status.is_wt_new() {
                        "A"
                    } else if status.is_index_deleted() || status.is_wt_deleted() {
                        "D"
                    } else {
                        "?"
                    };
                    FileStatus {
                        path: entry.path().unwrap_or("").to_string(),
                        status: label.to_string(),
                    }
                })
                .collect();

            Ok::<_, git2::Error>(files)
        })
        .await;

        if let Ok(Ok(files)) = result {
            self.file_statuses = files;
            self.status_list_state.select(Some(0));
        }
    }

    pub async fn load_diff_for_selected_commit(&mut self) {
        let idx = self.commit_list_state.selected().unwrap_or(0);
        let Some(commit) = self.commits.get(idx) else {
            return;
        };
        let hash: String = commit.hash.clone();
        let path = self.repo_path.clone();

        let result = task::spawn_blocking(move || {
            let repo: Repository = Repository::open(&path)?;
            let oid = repo.revparse_single(&hash)?.id();
            let commit: git2::Commit = repo.find_commit(oid)?;
            let tree: git2::Tree = commit.tree()?;
            let parent_tree = commit.parent(0).ok().and_then(|p| p.tree().ok());

            let diff: git2::Diff =
                repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
            let mut lines = vec![];
            diff.print(git2::DiffFormat::Patch, |_, _, line| {
                let content = std::str::from_utf8(line.content())
                    .unwrap_or("")
                    .to_string();
                lines.push(format!("{}{}", line.origin(), content));
                true
            })?;
            Ok::<_, git2::Error>(lines)
        })
        .await;

        if let Ok(Ok(lines)) = result {
            self.diff_content = lines;
            self.diff_scroll = 0;
            self.active_tab = Tab::Diff;
        }
    }

    pub async fn handle_key(&mut self, key: KeyEvent) {
        // Clear errors on any keypress
        self.error_message = None;

        match key.code {
            KeyCode::Char('q') => self.running = false,

            // Tab switching
            KeyCode::Char('1') => self.active_tab = Tab::Commits,
            KeyCode::Char('2') => self.active_tab = Tab::Branches,
            KeyCode::Char('3') => self.active_tab = Tab::Status,
            KeyCode::Char('4') => self.active_tab = Tab::Diff,

            // Scroll diff
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == Tab::Diff => {
                self.diff_scroll = self.diff_scroll.saturating_add(1);
            }
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == Tab::Diff => {
                self.diff_scroll = self.diff_scroll.saturating_sub(1);
            }

            // Navigation
            KeyCode::Down | KeyCode::Char('j') => self.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.select_prev(),

            // Enter on commits → load diff
            KeyCode::Enter if self.active_tab == Tab::Commits => {
                self.load_diff_for_selected_commit().await;
            }

            // Refresh
            KeyCode::Char('r') => self.load_initial_data().await,

            _ => {}
        }
    }

    fn select_next(&mut self) {
        match self.active_tab {
            Tab::Commits => list_next(&mut self.commit_list_state, self.commits.len()),
            Tab::Branches => list_next(&mut self.branch_list_state, self.branches.len()),
            Tab::Status => list_next(&mut self.status_list_state, self.file_statuses.len()),
            Tab::Diff => self.diff_scroll = self.diff_scroll.saturating_add(1),
        }
    }

    fn select_prev(&mut self) {
        match self.active_tab {
            Tab::Commits => list_prev(&mut self.commit_list_state),
            Tab::Branches => list_prev(&mut self.branch_list_state),
            Tab::Status => list_prev(&mut self.status_list_state),
            Tab::Diff => self.diff_scroll = self.diff_scroll.saturating_sub(1),
        }
    }

    pub async fn on_tick(&mut self) {
        // Periodic refresh logic (e.g. every N ticks re-check status)
    }
}

fn list_next(state: &mut ListState, len: usize) {
    if len == 0 {
        return;
    }
    let next = state.selected().map(|i| (i + 1).min(len - 1)).unwrap_or(0);
    state.select(Some(next));
}

fn list_prev(state: &mut ListState) {
    let prev = state.selected().map(|i| i.saturating_sub(1)).unwrap_or(0);
    state.select(Some(prev));
}
