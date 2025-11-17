/**
 * Mobile header component with menu button
 */
import { MenuIcon } from "./Icons";

interface MobileHeaderProps {
  onMenuClick: () => void;
  title: string;
  subtitle?: string;
}

export function MobileHeader({ onMenuClick, title, subtitle }: MobileHeaderProps) {
  return (
    <div className="lg:hidden sticky top-0 z-20 bg-base-100 border-b border-base-300 mb-6 -mx-4 sm:-mx-6 lg:mx-0 px-4 sm:px-6 lg:px-0 py-4">
      <div className="flex items-center gap-3">
        <button
          onClick={onMenuClick}
          className="btn btn-ghost btn-sm btn-square"
          aria-label="Open menu"
        >
          <MenuIcon className="w-6 h-6" />
        </button>
        <div className="flex-1 min-w-0">
          <h1 className="text-xl font-bold truncate">{title}</h1>
          {subtitle && (
            <p className="text-xs text-base-content/60 truncate">{subtitle}</p>
          )}
        </div>
      </div>
    </div>
  );
}

