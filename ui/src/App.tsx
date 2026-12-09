import { useEffect } from "react";
import { HashRouter, NavLink, Route, Routes } from "react-router-dom";
import { listen } from "@tauri-apps/api/event";
import { useQueryClient } from "@tanstack/react-query";
import Home from "./pages/Home";
import Library from "./pages/Library";
import Settings from "./pages/Settings";
import Details from "./pages/Details";
import Collections from "./pages/Collections";

const linkClass = ({ isActive }: { isActive: boolean }) =>
  `block rounded-panel px-3 py-2 text-sm ${isActive ? "bg-surface-2 text-text" : "text-muted"}`;

export default function App() {
  const qc = useQueryClient();
  useEffect(() => {
    const un = listen("playback-ended", () => qc.invalidateQueries());
    return () => {
      un.then((f) => f());
    };
  }, [qc]);
  return (
    <HashRouter>
      <div className="app-shell flex h-screen bg-bg text-text">
        <nav className="app-nav w-48 shrink-0 space-y-1 border-r border-border p-4">
          <div className="mb-6 px-3 text-lg font-semibold">mmovie</div>
          <NavLink to="/" className={linkClass}>Home</NavLink>
          <NavLink to="/library" className={linkClass}>Library</NavLink>
          <NavLink to="/collections" className={linkClass}>Collections</NavLink>
          <NavLink to="/settings" className={linkClass}>Settings</NavLink>
        </nav>
        <main className="min-w-0 flex-1 overflow-y-auto">
          <Routes>
            <Route path="/" element={<Home />} />
            <Route path="/library" element={<Library />} />
            <Route path="/settings" element={<Settings />} />
            <Route path="/collections" element={<Collections />} />
            <Route path="/title/:id" element={<Details />} />
          </Routes>
        </main>
      </div>
    </HashRouter>
  );
}
