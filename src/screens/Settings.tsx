/**
 * Settings screen
 */
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { useAuthStore } from "../stores/authStore";
import { useThemeStore } from "../stores/themeStore";
import { checkCloudflared, type CloudflaredInfo } from "../lib/api";
import { MobileHeader } from "../components/MobileHeader";

interface SettingsProps {
  onMenuClick?: () => void;
}

export function Settings({ onMenuClick }: SettingsProps) {
  const navigate = useNavigate();
  const { isAuthenticated, logout } = useAuthStore();
  const { theme, setTheme } = useThemeStore();
  const [cloudflaredInfo, setCloudflaredInfo] = useState<CloudflaredInfo | null>(null);
  const [autoStart, setAutoStart] = useState(false);

  useEffect(() => {
    if (!isAuthenticated) {
      navigate("/auth");
      return;
    }
    checkCloudflaredStatus();
    // Load auto-start setting from localStorage
    const saved = localStorage.getItem("autoStartTunnels");
    if (saved) {
      setAutoStart(saved === "true");
    }
  }, [isAuthenticated, navigate]);

  const checkCloudflaredStatus = async () => {
    try {
      const info = await checkCloudflared();
      setCloudflaredInfo(info);
    } catch (error) {
      console.error("Failed to check cloudflared status:", error);
    }
  };

  const handleAutoStartChange = (value: boolean) => {
    setAutoStart(value);
    localStorage.setItem("autoStartTunnels", value.toString());
  };

  const handleLogout = async () => {
    await logout();
    navigate("/auth");
  };

  if (!isAuthenticated) {
    return null;
  }

  return (
    <div>
      {onMenuClick && (
        <MobileHeader
          onMenuClick={onMenuClick}
          title="Settings"
          subtitle="Manage your application preferences and account settings"
        />
      )}
      <div className="mb-8 hidden lg:block">
        <h1 className="text-4xl font-bold mb-2">Settings</h1>
        <p className="text-base-content/60 text-sm">
          Manage your application preferences and account settings
        </p>
      </div>

      <div className="space-y-6 max-w-2xl">
        {/* Appearance Section */}
        <div className="card bg-base-100 shadow-md border border-base-300">
          <div className="card-body p-6">
            <div className="flex items-center gap-3 mb-5">
              <div className="w-10 h-10 rounded-lg bg-primary/10 flex items-center justify-center flex-shrink-0">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  className="h-5 w-5 text-primary"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zm0 0h12a2 2 0 002-2v-4a2 2 0 00-2-2h-2.343M11 7.343l1.657-1.657a2 2 0 012.828 0l2.829 2.829a2 2 0 010 2.828l-8.486 8.485M7 17h.01"
                  />
                </svg>
              </div>
              <h2 className="card-title text-xl mb-0">Appearance</h2>
            </div>
            <div className="form-control">
              <label className="label">
                <span className="label-text font-medium">Theme</span>
              </label>
              <div className="flex gap-2 mt-2">
                <button
                  className={`btn flex-1 transition-all duration-200 ${
                    theme === "light" 
                      ? "btn-primary" 
                      : "btn-outline hover:btn-primary"
                  }`}
                  onClick={() => setTheme("light")}
                >
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    className="h-5 w-5 mr-2"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth="2"
                      d="M12 3v1m0 16v1m9-9h-1M4 12H3m15.364 6.364l-.707-.707M6.343 6.343l-.707-.707m12.728 0l-.707.707M6.343 17.657l-.707.707M16 12a4 4 0 11-8 0 4 4 0 018 0z"
                    />
                  </svg>
                  Light
                </button>
                <button
                  className={`btn flex-1 transition-all duration-200 ${
                    theme === "dark" 
                      ? "btn-primary" 
                      : "btn-outline hover:btn-primary"
                  }`}
                  onClick={() => setTheme("dark")}
                >
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    className="h-5 w-5 mr-2"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth="2"
                      d="M20.354 15.354A9 9 0 018.646 3.646 9.003 9.003 0 0012 21a9.003 9.003 0 008.354-5.646z"
                    />
                  </svg>
                  Dark
                </button>
              </div>
            </div>
          </div>
        </div>

        {/* General Section */}
        <div className="card bg-base-100 shadow-md border border-base-300">
          <div className="card-body p-6">
            <div className="flex items-center gap-3 mb-5">
              <div className="w-10 h-10 rounded-lg bg-secondary/10 flex items-center justify-center flex-shrink-0">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  className="h-5 w-5 text-secondary"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z"
                  />
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                  />
                </svg>
              </div>
              <h2 className="card-title text-xl mb-0">General</h2>
            </div>
            <div className="form-control">
              <label className="label cursor-pointer justify-start gap-4 py-4">
                <input
                  type="checkbox"
                  className="toggle toggle-primary"
                  checked={autoStart}
                  onChange={(e) => handleAutoStartChange(e.target.checked)}
                />
                <div className="flex-1">
                  <span className="label-text font-medium">Auto-start tunnels on launch</span>
                  <p className="text-xs text-base-content/60 mt-1">
                    Automatically start all tunnels when the application launches
                  </p>
                </div>
              </label>
            </div>
          </div>
        </div>

        {/* cloudflared Section */}
        <div className="card bg-base-100 shadow-md border border-base-300">
          <div className="card-body p-6">
            <div className="flex items-center gap-3 mb-5">
              <div className="w-10 h-10 rounded-lg bg-accent/10 flex items-center justify-center flex-shrink-0">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  className="h-5 w-5 text-accent"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"
                  />
                </svg>
              </div>
              <h2 className="card-title text-xl mb-0">cloudflared</h2>
            </div>
            <div className="space-y-4">
              <div className="flex items-center justify-between">
                <span className="text-sm font-medium">Status:</span>
                {cloudflaredInfo === null ? (
                  <span className="loading loading-spinner loading-sm"></span>
                ) : cloudflaredInfo.installed ? (
                  <span className="badge badge-success badge-lg gap-2">
                    <svg
                      xmlns="http://www.w3.org/2000/svg"
                      className="h-4 w-4"
                      fill="none"
                      viewBox="0 0 24 24"
                      stroke="currentColor"
                    >
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth="2"
                        d="M5 13l4 4L19 7"
                      />
                    </svg>
                    Installed
                  </span>
                ) : (
                  <span className="badge badge-error badge-lg gap-2">
                    <svg
                      xmlns="http://www.w3.org/2000/svg"
                      className="h-4 w-4"
                      fill="none"
                      viewBox="0 0 24 24"
                      stroke="currentColor"
                    >
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth="2"
                        d="M6 18L18 6M6 6l12 12"
                      />
                    </svg>
                    Not Installed
                  </span>
                )}
              </div>
              {cloudflaredInfo?.installed && cloudflaredInfo.path && (
                <div className="flex flex-col gap-1">
                  <span className="text-sm font-medium">Path:</span>
                  <code className="px-3 py-2 bg-base-200 rounded text-xs font-mono break-all">
                    {cloudflaredInfo.path}
                  </code>
                </div>
              )}
              {!cloudflaredInfo?.installed && (
                <div className="alert alert-warning shadow-sm">
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    className="stroke-current shrink-0 h-6 w-6"
                    fill="none"
                    viewBox="0 0 24 24"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth="2"
                      d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"
                    />
                  </svg>
                  <div>
                    <h3 className="font-bold">cloudflared not found</h3>
                    <div className="text-xs mt-1">
                      Please install cloudflared to use tunnels.{" "}
                      <a
                        href="https://developers.cloudflare.com/cloudflare-one/connections/connect-apps/install-and-setup/installation/"
                        target="_blank"
                        rel="noopener noreferrer"
                        className="link link-primary hover:underline"
                      >
                        Installation instructions →
                      </a>
                    </div>
                  </div>
                </div>
              )}
              <button
                className="btn btn-sm btn-outline w-full sm:w-auto"
                onClick={checkCloudflaredStatus}
              >
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  className="h-4 w-4 mr-2"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                  />
                </svg>
                Refresh Status
              </button>
            </div>
          </div>
        </div>

        {/* Account Section */}
        <div className="card bg-base-100 shadow-md border border-base-300">
          <div className="card-body p-6">
            <div className="flex items-center gap-3 mb-5">
              <div className="w-10 h-10 rounded-lg bg-error/10 flex items-center justify-center flex-shrink-0">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  className="h-5 w-5 text-error"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z"
                  />
                </svg>
              </div>
              <h2 className="card-title text-xl mb-0">Account</h2>
            </div>
            <div className="flex justify-end">
              <button 
                className="btn btn-error btn-outline hover:btn-error w-full sm:w-auto min-w-[120px]"
                onClick={handleLogout}
              >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                className="h-5 w-5 mr-2"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth="2"
                  d="M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1"
                />
              </svg>
              Logout
            </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

