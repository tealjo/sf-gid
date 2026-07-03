# Super fast git dashboard (sf-gid)

`sf-gid` is a blazing-fast terminal user interface (TUI) application designed to provide a quick and efficient overview of your Git repositories. Built with Rust, it leverages `ratatui` for a responsive and interactive experience, allowing you to navigate through commits, branches, and the working tree status with ease.

## Features

- **Commits View**: Browse recent commits with their hash, author, message, and timestamp.
- **Branches View**: See all local branches and easily identify the current active branch.
- **Status View**: Get a clear overview of your working directory, showing modified, added, and deleted files.
- **Diff View**: Select a commit to see its detailed diff, helping you understand changes quickly.
- **Intuitive Navigation**: Navigate through tabs and lists using familiar `j`/`k` (down/up) keys.
- **Real-time Updates**: Refresh data with a single keypress (`r`).

## Installation

To install `sf-gid`, you'll need [Rust and Cargo](https://www.rust-lang.org/tools/install) installed on your system.

```bash
cargo install sf-gid
```

Alternatively, you can clone the repository and build from source:

```bash
git clone https://github.com/your_username/sf-gid.git # Replace with your repo URL
cd sf-gid
cargo build --release
```

After building, the executable will be located at `target/release/sf-gid`. You might want to add this directory to your system's `PATH` for easier access.

## Usage

Navigate to your Git repository and run `sf-gid`:

```bash
sf-gid
```

You can also specify a different repository path:

```bash
sf-gid --repo /path/to/your/repo
```

Or start directly on a specific tab:

```bash
sf-gid --view branches
```

### Keybindings

| Key          | Action                       |
| ------------ | ---------------------------- |
| `q`          | Quit the application         |
| `1`          | Switch to Commits tab        |
| `2`          | Switch to Branches tab       |
| `3`          | Switch to Status tab         |
| `4`          | Switch to Diff tab           |
| `j` or `↓`   | Navigate down in lists/diff  |
| `k` or `↑`   | Navigate up in lists/diff    |
| `Enter`      | View diff for selected commit |
| `r`          | Refresh current view data    |

## Technologies Used

-   **Rust**: The core programming language.
-   **`ratatui`**: For building the terminal user interface.
-   **`crossterm`**: For terminal event handling.
-   **`git2`**: Rust bindings for libgit2, used for Git repository interactions.
-   **`tokio`**: Asynchronous runtime for handling concurrent operations.
-   **`clap`**: For command-line argument parsing.

<!--## Contributing

Contributions are welcome! If you have any suggestions, bug reports, or want to contribute code, please feel free to open an issue or a pull request on the [GitHub repository](https://github.com/your_username/sf-gid).-->

## License

This project is licensed under the MIT License. See the `LICENSE` file for details.
