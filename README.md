# Spotlight Search for Windows

A beautiful, fast file search application inspired by macOS Spotlight, built with Tauri, React, and Tailwind CSS.

## Features

- ⚡ **Lightning Fast Search**: Fuzzy search with instant results
- 🎨 **Beautiful UI**: Modern glassmorphism design with smooth animations
- 📁 **Smart Indexing**: Indexes common directories (Desktop, Documents, Downloads, etc.)
- 🚀 **Application Search**: Search and launch installed applications with their icons
- 🔍 **Fuzzy Matching**: Find files even with typos
- ⌨️ **Keyboard Navigation**: Full keyboard support (Arrow keys, Enter, Escape)
- 🪟 **Always on Top**: Quick access overlay window
- 🎯 **File Type Icons**: Visual file type identification
- 🔔 **System Tray**: Runs in background with system tray icon
- 🏁 **Auto-Start**: Automatically starts with Windows/macOS/Linux
- 📊 **Progress Indicator**: Visual feedback during indexing

## How It Works

Similar to macOS Spotlight:
1. **Indexing**: Scans and indexes files from common directories on startup
2. **Fast Search**: Uses Fuse.js for fuzzy matching with inverted index
3. **Real-time Results**: Instant search as you type
4. **Native Performance**: Rust backend for fast file system operations

## Installation

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri:dev

# Build for production
npm run tauri:build
```

## Usage

### Keyboard Shortcuts
- **Cmd+Space** (macOS) or **Ctrl+Space** (Windows/Linux): Toggle window visibility
- Type to search files
- Use ↑↓ arrow keys to navigate results
- Press **Enter** to open selected file
- Press **Escape** to hide window
- Click outside the window to hide it automatically

## Tech Stack

- **Frontend**: React + Tailwind CSS
- **Backend**: Rust (Tauri)
- **Search**: Fuse.js (fuzzy search)
- **Icons**: Lucide React

## Customization

Edit `src-tauri/src/main.rs` to customize:
- Search directories
- Max depth for indexing
- File filters

Edit `src/App.jsx` to customize:
- UI appearance
- Search behavior
- Keyboard shortcuts
