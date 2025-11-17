/**
 * Main App component
 */
import { useEffect, useState } from "react";
import { BrowserRouter, Routes, Route, Navigate, useLocation } from "react-router-dom";
import { Sidebar } from "./components/Sidebar";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { AuthScreen } from "./screens/AuthScreen";
import { Dashboard } from "./screens/Dashboard";
import { CreateTunnel } from "./screens/CreateTunnel";
import { Metrics } from "./screens/Metrics";
import { Settings } from "./screens/Settings";
import { useAuthStore } from "./stores/authStore";
import { useThemeStore } from "./stores/themeStore";
import { listen } from "@tauri-apps/api/event";

function AppContent() {
  const { isAuthenticated, loadCredentials } = useAuthStore();
  const { theme, setTheme } = useThemeStore();
  const location = useLocation();
  const [isMobileMenuOpen, setIsMobileMenuOpen] = useState(false);

  useEffect(() => {
    // Only auto-authenticate if we're not on the auth screen
    // This allows the auth screen to load credentials for form population
    if (location.pathname !== "/auth") {
      loadCredentials();
    }

    // Set initial theme (this will override the HTML default if a saved theme exists)
    setTheme(theme);
  }, [loadCredentials, setTheme, location.pathname]);

  useEffect(() => {
    // Listen for system tray events
    const setupTrayListeners = async () => {
      const unlisten = await listen<string>("tray-action", (event) => {
        const action = event.payload;
        switch (action) {
          case "start-all":
            // Handle start all tunnels
            console.log("Start all tunnels from tray");
            break;
          case "stop-all":
            // Handle stop all tunnels
            console.log("Stop all tunnels from tray");
            break;
          case "dashboard":
            // Navigate to dashboard (handled by router)
            window.location.href = "/";
            break;
          case "settings":
            // Navigate to settings
            window.location.href = "/settings";
            break;
        }
      });

      return () => {
        unlisten();
      };
    };

    setupTrayListeners();
  }, []);

  // Close mobile menu when route changes
  useEffect(() => {
    setIsMobileMenuOpen(false);
  }, [location.pathname]);

  return (
    <div className="min-h-screen bg-base-100 transition-colors duration-200">
      {isAuthenticated ? (
        <div className="flex min-h-screen">
          <Sidebar 
            isMobileOpen={isMobileMenuOpen} 
            onMobileClose={() => setIsMobileMenuOpen(false)} 
          />
          <main className="flex-1 overflow-x-hidden lg:ml-64">
            <div className="container-page py-4 sm:py-6 lg:py-8">
              <Routes>
                <Route 
                  path="/" 
                  element={<Dashboard onMenuClick={() => setIsMobileMenuOpen(true)} />} 
                />
                <Route 
                  path="/create" 
                  element={<CreateTunnel onMenuClick={() => setIsMobileMenuOpen(true)} />} 
                />
                <Route 
                  path="/metrics" 
                  element={<Metrics onMenuClick={() => setIsMobileMenuOpen(true)} />} 
                />
                <Route 
                  path="/settings" 
                  element={<Settings onMenuClick={() => setIsMobileMenuOpen(true)} />} 
                />
                <Route path="*" element={<Navigate to="/" replace />} />
              </Routes>
            </div>
          </main>
        </div>
      ) : (
        <Routes>
          <Route path="/auth" element={<AuthScreen />} />
          <Route path="*" element={<Navigate to="/auth" replace />} />
        </Routes>
      )}
    </div>
  );
}

function App() {
  return (
    <ErrorBoundary>
      <BrowserRouter>
        <AppContent />
      </BrowserRouter>
    </ErrorBoundary>
  );
}

export default App;

