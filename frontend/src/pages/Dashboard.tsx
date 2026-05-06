import { useNavigate } from "react-router-dom";
import { logout } from "../lib/api";
import {
  BookOpen,
  Lightbulb,
  Share2,
  Globe,
  Settings,
  LogOut,
  BarChart3,
  FileText,
} from "lucide-react";

const navItems = [
  { icon: BookOpen, label: "Library", path: "/library" },
  { icon: Lightbulb, label: "Knowledge", path: "/knowledge" },
  { icon: BarChart3, label: "Graph", path: "/graph" },
  { icon: Globe, label: "Scout", path: "/scout" },
  { icon: FileText, label: "Articles", path: "/articles" },
  { icon: Share2, label: "Publish", path: "/publish" },
  { icon: Settings, label: "Settings", path: "/settings" },
];

export default function DashboardPage() {
  const navigate = useNavigate();

  const handleLogout = async () => {
    await logout();
    navigate("/login");
    window.location.reload();
  };

  return (
    <div className="min-h-screen bg-background flex">
      {/* Sidebar */}
      <aside className="w-64 border-r border-border bg-card flex flex-col">
        <div className="p-6">
          <h1 className="text-xl font-semibold tracking-tight text-foreground">
            Lumina
          </h1>
        </div>

        <nav className="flex-1 px-3 space-y-1">
          {navItems.map((item) => (
            <button
              key={item.path}
              onClick={() => navigate(item.path)}
              className="w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm text-muted-foreground hover:text-foreground hover:bg-accent transition-colors"
            >
              <item.icon className="w-4 h-4" />
              {item.label}
            </button>
          ))}
        </nav>

        <div className="p-3 border-t border-border">
          <button
            onClick={handleLogout}
            className="w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm text-muted-foreground hover:text-destructive hover:bg-destructive/10 transition-colors"
          >
            <LogOut className="w-4 h-4" />
            Sign out
          </button>
        </div>
      </aside>

      {/* Main content */}
      <main className="flex-1 p-8">
        <div className="max-w-4xl mx-auto space-y-8">
          <div>
            <h2 className="text-2xl font-semibold text-foreground">Dashboard</h2>
            <p className="text-muted-foreground mt-1">
              Welcome to your knowledge workspace
            </p>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {navItems.slice(0, 6).map((item) => (
              <button
                key={item.path}
                onClick={() => navigate(item.path)}
                className="p-6 rounded-xl border border-border bg-card hover:bg-accent/50 transition-colors text-left space-y-3"
              >
                <item.icon className="w-6 h-6 text-primary" />
                <div>
                  <h3 className="font-medium text-foreground">{item.label}</h3>
                  <p className="text-sm text-muted-foreground mt-1">
                    Manage your {item.label.toLowerCase()}
                  </p>
                </div>
              </button>
            ))}
          </div>
        </div>
      </main>
    </div>
  );
}
