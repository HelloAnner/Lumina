import { Routes, Route, Navigate } from "react-router-dom";
import type { ReactNode } from "react";
import { ThemeProvider } from "@/components/theme-provider";
import { Sidebar } from "@/components/layout/sidebar";

// Pages
import LoginPage from "./pages/Login";
import RegisterPage from "./pages/Register";
import LibraryPage from "./pages/Library";
import UploadBookPage from "./pages/UploadBook";
import ReaderPage from "./pages/Reader";
import KnowledgePage from "./pages/Knowledge";
import GraphPage from "./pages/Graph";
import ScoutPage from "./pages/Scout";
import ArticlesPage from "./pages/Articles";
import SettingsPage from "./pages/Settings";
import PublishPage from "./pages/Publish";
import SourcesPage from "./pages/Sources";

function App() {
  return (
    <ThemeProvider>
      <Routes>
        <Route path="/" element={<Navigate to="/library" replace />} />
        <Route path="/login" element={<Navigate to="/library" replace />} />
        <Route path="/register" element={<Navigate to="/library" replace />} />
        <Route path="/auth/login" element={<LoginPage />} />
        <Route path="/auth/register" element={<RegisterPage />} />
        <Route path="/library" element={<AppShell><LibraryPage /></AppShell>} />
        <Route path="/library/upload" element={<AppShell><UploadBookPage /></AppShell>} />
        <Route path="/reader/:bookId" element={<AppShell><ReaderPage /></AppShell>} />
        <Route path="/knowledge" element={<AppShell><KnowledgePage /></AppShell>} />
        <Route path="/graph" element={<AppShell><GraphPage /></AppShell>} />
        <Route path="/scout" element={<AppShell><ScoutPage /></AppShell>} />
        <Route path="/articles" element={<AppShell><ArticlesPage /></AppShell>} />
        <Route path="/settings" element={<AppShell><SettingsPage /></AppShell>} />
        <Route path="/publish" element={<AppShell><PublishPage /></AppShell>} />
        <Route path="/sources" element={<AppShell><SourcesPage /></AppShell>} />
        <Route path="*" element={<Navigate to="/library" replace />} />
      </Routes>
    </ThemeProvider>
  );
}

function AppShell({ children }: { children: ReactNode }) {
  return (
    <div className="flex h-screen overflow-hidden bg-base">
      <Sidebar />
      <main className="flex-1 overflow-y-auto">{children}</main>
    </div>
  );
}

export default App;
