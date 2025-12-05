import { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import { appWindow } from '@tauri-apps/api/window';
import { convertFileSrc } from '@tauri-apps/api/tauri';
import { Search, File, Folder, FileText, Image, Music, Video, Code, Archive, AppWindow } from 'lucide-react';
import Fuse from 'fuse.js';

const getFileIcon = (entry) => {
  const iconClass = "w-5 h-5";
  
  // If it's an application with an icon
  if (entry.type === 'app') {
    if (entry.icon) {
      return (
        <img 
          src={convertFileSrc(entry.icon)} 
          alt={entry.name}
          className="w-8 h-8 rounded-lg object-cover"
          onError={(e) => {
            e.target.style.display = 'none';
            e.target.nextSibling.style.display = 'block';
          }}
        />
      );
    }
    return <AppWindow className={iconClass} />;
  }
  
  // File icons
  const ext = entry.path.split('.').pop().toLowerCase();
  
  if (ext === 'folder') return <Folder className={iconClass} />;
  if (['jpg', 'jpeg', 'png', 'gif', 'svg', 'webp'].includes(ext)) return <Image className={iconClass} />;
  if (['mp3', 'wav', 'flac', 'ogg'].includes(ext)) return <Music className={iconClass} />;
  if (['mp4', 'avi', 'mkv', 'mov'].includes(ext)) return <Video className={iconClass} />;
  if (['js', 'jsx', 'ts', 'tsx', 'py', 'java', 'cpp', 'c', 'rs'].includes(ext)) return <Code className={iconClass} />;
  if (['zip', 'rar', '7z', 'tar', 'gz'].includes(ext)) return <Archive className={iconClass} />;
  if (['txt', 'md', 'doc', 'docx', 'pdf'].includes(ext)) return <FileText className={iconClass} />;
  return <File className={iconClass} />;
};

function App() {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [isIndexing, setIsIndexing] = useState(false);
  const [indexingProgress, setIndexingProgress] = useState(0);
  const [totalFiles, setTotalFiles] = useState(0);
  const inputRef = useRef(null);
  const fuseRef = useRef(null);
  const containerRef = useRef(null);

  useEffect(() => {
    // Don't focus input on mount - window is hidden
    startIndexing();
    // Don't position or resize on mount - window is hidden
    
    // Listen for window shown event to reset and focus
    const unlisten = appWindow.listen('window-shown', () => {
      setQuery('');
      setResults([]);
      setSelectedIndex(0);
      // Position and resize when window is shown
      positionWindowAtTop();
      updateWindowSize();
      setTimeout(() => {
        inputRef.current?.focus();
      }, 100);
    });
    
    return () => {
      unlisten.then(fn => fn());
    };
  }, []);

  const positionWindowAtTop = async () => {
    try {
      // Position window at top center with some spacing from the edge
      await invoke('position_window_top');
    } catch (error) {
      console.error('Error positioning window:', error);
    }
  };

  useEffect(() => {
    // Only update size if window is visible
    appWindow.isVisible().then(visible => {
      if (visible) {
        updateWindowSize();
      }
    });
  }, [results, query]);

  const updateWindowSize = async () => {
    const width = 800;
    const heightWhenNotSearching = 72;
    const heightWhenSearching = 400;
    
    try {
      if (!query || query.trim() === '') {
        // Not searching - show only search bar (height 72)
        console.log('Resizing to 72px');
        await invoke('resize_window', { width, height: heightWhenNotSearching });
      } else {
        // Searching anything - expand to height 400
        console.log('Resizing to 400px');
        await invoke('resize_window', { width, height: heightWhenSearching });
      }
    } catch (error) {
      console.error('Error resizing window:', error);
    }
  };

  const startIndexing = async () => {
    setIsIndexing(true);
    setIndexingProgress(0);
    
    try {
      // Start indexing in background
      const files = await invoke('index_files');
      setTotalFiles(files.length);
      
      // Simulate progress for visual feedback
      const progressInterval = setInterval(() => {
        setIndexingProgress(prev => {
          if (prev >= 90) {
            clearInterval(progressInterval);
            return prev;
          }
          return prev + 10;
        });
      }, 100);
      
      fuseRef.current = new Fuse(files, {
        keys: ['name', 'path'],
        threshold: 0.3,
        includeScore: true,
        minMatchCharLength: 1,
      });
      
      clearInterval(progressInterval);
      setIndexingProgress(100);
      
      // Hide progress bar after completion
      setTimeout(() => {
        setIsIndexing(false);
      }, 500);
    } catch (error) {
      console.error('Indexing error:', error);
      setIsIndexing(false);
    }
  };

  useEffect(() => {
    if (!query.trim()) {
      setResults([]);
      setSelectedIndex(0);
      return;
    }

    if (fuseRef.current) {
      const searchResults = fuseRef.current.search(query);
      setResults(searchResults.slice(0, 10).map(r => r.item));
      setSelectedIndex(0);
    }
  }, [query]);

  const handleKeyDown = async (e) => {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      setSelectedIndex(prev => Math.min(prev + 1, results.length - 1));
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setSelectedIndex(prev => Math.max(prev - 1, 0));
    } else if (e.key === 'Enter' && results[selectedIndex]) {
      await openFile(results[selectedIndex]);
      // Hide window after opening file
      await appWindow.hide();
    } else if (e.key === 'Escape') {
      // Hide window on Escape
      await appWindow.hide();
    }
  };

  const openFile = async (entry) => {
    try {
      await invoke('open_file', { 
        path: entry.path,
        entryType: entry.type || 'file'
      });
    } catch (error) {
      console.error('Error opening file:', error);
    }
  };

  const formatFileSize = (bytes) => {
    if (!bytes) return '';
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(1024));
    return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${sizes[i]}`;
  };

  return (
    <div className="h-screen bg-slate-800/95 flex items-start justify-center overflow-hidden">
      <div ref={containerRef} className="w-full h-full flex flex-col">
        {/* Search Box */}
        <div className="bg-slate-700/50 backdrop-blur-2xl shadow-2xl border-b border-slate-600/50 flex flex-col h-full">
          <div className="flex-shrink-0">
            <div className={`flex items-center px-6 py-4 ${query || results.length > 0 || isIndexing ? 'border-b border-slate-600/30' : ''}`}>
              <Search className="w-6 h-6 text-slate-400 mr-4" />
              <input
                ref={inputRef}
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                onKeyDown={handleKeyDown}
                placeholder="Search"
                className="flex-1 bg-transparent text-white text-xl placeholder-slate-500 outline-none"
              />
              {isIndexing && (
                <div className="text-xs text-slate-400 ml-3">
                  {totalFiles > 0 ? `${totalFiles} files` : 'Indexing...'}
                </div>
              )}
            </div>
            
            {/* Progress Bar */}
            {isIndexing && (
              <div className="px-6 pb-3">
                <div className="w-full bg-slate-600/30 rounded-full h-1 overflow-hidden">
                  <div 
                    className="h-full bg-blue-500 transition-all duration-300 ease-out"
                    style={{ width: `${indexingProgress}%` }}
                  />
                </div>
              </div>
            )}
          </div>

          {/* Results - Only this section scrolls */}
          {results.length > 0 && (
            <div className="overflow-y-auto flex-1">
              {results.map((file, index) => (
                <div
                  key={file.path}
                  onClick={() => openFile(file)}
                  className={`px-6 py-3.5 cursor-pointer transition-all duration-100 flex items-center gap-4 ${
                    index === selectedIndex
                      ? 'bg-blue-500/25 border-l-4 border-blue-500'
                      : 'hover:bg-slate-600/20 border-l-4 border-transparent'
                  }`}
                >
                  <div className={`flex items-center justify-center ${index === selectedIndex ? 'text-blue-400' : 'text-slate-400'}`}>
                    {getFileIcon(file)}
                  </div>
                  <div className="flex-1 min-w-0">
                    <div className={`font-medium truncate ${index === selectedIndex ? 'text-white' : 'text-slate-200'}`}>
                      {file.name}
                      {file.type === 'app' && (
                        <span className="ml-2 text-xs px-2 py-0.5 bg-blue-500/20 text-blue-400 rounded">App</span>
                      )}
                    </div>
                    <div className="text-slate-500 text-sm truncate mt-0.5">{file.path}</div>
                  </div>
                  {file.size && (
                    <div className="text-slate-500 text-sm">{formatFileSize(file.size)}</div>
                  )}
                </div>
              ))}
            </div>
          )}

          {/* Empty State - Only show when typing */}
          {query && results.length === 0 && !isIndexing && (
            <div className="px-6 py-8 text-center text-slate-400 flex-shrink-0">
              No results found
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default App;
