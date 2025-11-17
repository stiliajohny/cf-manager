/**
 * Sidebar navigation component
 */
import { Link, useLocation, useNavigate } from "react-router-dom";
import { DashboardIcon, PlusIcon, MetricsIcon, SettingsIcon, CloseIcon } from "./Icons";

interface NavItem {
  path: string;
  label: string;
  icon: React.ReactNode;
}

interface SidebarProps {
  isMobileOpen?: boolean;
  onMobileClose?: () => void;
}

export function Sidebar({ isMobileOpen = false, onMobileClose }: SidebarProps) {
  const location = useLocation();
  const navigate = useNavigate();

  const navItems: NavItem[] = [
    { path: "/", label: "Dashboard", icon: <DashboardIcon /> },
    { path: "/create", label: "Create Tunnel", icon: <PlusIcon /> },
    { path: "/metrics", label: "Metrics", icon: <MetricsIcon /> },
    { path: "/settings", label: "Settings", icon: <SettingsIcon /> },
  ];

  const handleLinkClick = (path: string) => {
    navigate(path);
    if (onMobileClose) {
      onMobileClose();
    }
  };

  const sidebarContent = (
    <>
      <div className="p-6 border-b border-base-300 flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold bg-gradient-to-r from-primary to-secondary bg-clip-text text-transparent">
            CF Tunnel Manager
          </h1>
          <p className="text-xs text-base-content/60 mt-1">Cloudflare Tunnel Management</p>
        </div>
        {onMobileClose && (
          <button
            onClick={onMobileClose}
            className="lg:hidden btn btn-ghost btn-sm btn-square"
            aria-label="Close menu"
          >
            <CloseIcon className="w-5 h-5" />
          </button>
        )}
      </div>
      <nav className="p-4">
        <ul className="menu menu-vertical gap-2">
          {navItems.map((item) => {
            const isActive = location.pathname === item.path;
            return (
              <li key={item.path}>
                <button
                  onClick={() => handleLinkClick(item.path)}
                  className={`
                    flex items-center gap-3 px-4 py-3 rounded-lg w-full text-left
                    transition-all duration-200 ease-smooth
                    ${isActive 
                      ? "bg-primary text-primary-content shadow-md font-semibold" 
                      : "hover:bg-base-300 text-base-content hover:text-primary"
                    }
                    active:scale-[0.98]
                  `}
                >
                  <span className="flex-shrink-0">{item.icon}</span>
                  <span className="text-sm">{item.label}</span>
                  {isActive && (
                    <span className="ml-auto w-2 h-2 rounded-full bg-primary-content"></span>
                  )}
                </button>
              </li>
            );
          })}
        </ul>
      </nav>
    </>
  );

  return (
    <>
      {/* Desktop Sidebar */}
      <aside className="w-64 min-h-screen bg-base-200 border-r border-base-300 shadow-sm hidden lg:block fixed left-0 top-0 z-30">
        {sidebarContent}
      </aside>

      {/* Mobile Drawer */}
      {onMobileClose && (
        <>
          {/* Backdrop */}
          <div
            className={`
              fixed inset-0 bg-black/50 z-40 transition-opacity duration-300 lg:hidden
              ${isMobileOpen ? "opacity-100" : "opacity-0 pointer-events-none"}
            `}
            onClick={onMobileClose}
            aria-hidden="true"
          />

          {/* Drawer */}
          <aside
            className={`
              fixed left-0 top-0 h-full w-64 bg-base-200 border-r border-base-300 shadow-xl z-50
              transform transition-transform duration-300 ease-out lg:hidden
              ${isMobileOpen ? "translate-x-0" : "-translate-x-full"}
            `}
          >
            {sidebarContent}
          </aside>
        </>
      )}
    </>
  );
}

