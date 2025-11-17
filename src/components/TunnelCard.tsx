/**
 * Tunnel card component
 */
import { useTunnelStore } from "../stores/tunnelStore";
import type { TunnelInfo } from "../lib/types";

interface TunnelCardProps {
  tunnel: TunnelInfo;
  isSelected?: boolean;
  onSelect?: (tunnelId: string) => void;
  selectionMode?: boolean;
}

export function TunnelCard({
  tunnel,
  isSelected = false,
  onSelect,
  selectionMode = false,
}: TunnelCardProps) {
  const { startTunnel, stopTunnel, deleteTunnel, loading } = useTunnelStore();

  const handleStart = async () => {
    try {
      await startTunnel(tunnel.id);
    } catch (error) {
      console.error("Failed to start tunnel:", error);
    }
  };

  const handleStop = async () => {
    try {
      await stopTunnel(tunnel.id);
    } catch (error) {
      console.error("Failed to stop tunnel:", error);
    }
  };

  const handleDelete = async () => {
    if (confirm(`Are you sure you want to delete tunnel "${tunnel.name}"?`)) {
      try {
        await deleteTunnel(tunnel.id);
      } catch (error) {
        console.error("Failed to delete tunnel:", error);
      }
    }
  };

  return (
    <div
      className={`
        card bg-base-100 shadow-md hover:shadow-xl
        border border-base-300
        transition-all duration-300 ease-out
        ${isSelected ? "ring-2 ring-primary ring-offset-2 shadow-lg" : ""}
        ${selectionMode ? "cursor-pointer hover:scale-[1.02]" : "hover:border-primary/50"}
      `}
      onClick={() => selectionMode && onSelect?.(tunnel.id)}
    >
      <div className="card-body p-4 sm:p-6">
        <div className="flex items-start justify-between mb-3 sm:mb-4 gap-2 sm:gap-3">
          <h2 className="card-title text-base sm:text-lg font-semibold mb-0 flex-1 min-w-0 break-words">{tunnel.name}</h2>
          {isSelected && selectionMode && (
            <div className="badge badge-primary badge-sm flex-shrink-0">Selected</div>
          )}
        </div>
        
        <div className="space-y-3 sm:space-y-4">
          <div className="flex items-center gap-2 flex-wrap">
            <span
              className={`
                badge badge-sm font-medium
                ${tunnel.is_running 
                  ? "badge-success shadow-sm" 
                  : "badge-error shadow-sm"
                }
              `}
            >
              <span className={`w-2 h-2 rounded-full mr-1.5 ${
                tunnel.is_running ? "bg-success-content" : "bg-error-content"
              }`}></span>
              {tunnel.is_running ? "Running" : "Stopped"}
            </span>
            <span className="badge badge-outline badge-sm">{tunnel.status}</span>
          </div>
          
          <div className="space-y-2 sm:space-y-2.5 text-xs sm:text-sm">
            <div className="flex flex-col sm:flex-row sm:items-center gap-1 sm:gap-2.5 text-base-content/80">
              <span className="font-medium text-base-content/60 sm:min-w-[60px]">Local:</span>
              <code className="px-2 sm:px-2.5 py-1 bg-base-200 rounded text-xs font-mono break-all">
                {tunnel.local_host}:{tunnel.local_port}
              </code>
            </div>
            {tunnel.hostname && (
              <div className="flex flex-col sm:flex-row sm:items-center gap-1 sm:gap-2.5 text-base-content/80">
                <span className="font-medium text-base-content/60 sm:min-w-[60px]">Hostname:</span>
                <a
                  href={`https://${tunnel.hostname}`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="link link-primary text-xs hover:underline break-all"
                >
                  {tunnel.hostname}
                </a>
              </div>
            )}
          </div>
        </div>
        
        {!selectionMode && (
          <div className="card-actions justify-end mt-4 sm:mt-6 pt-3 sm:pt-4 border-t border-base-300">
            <div className="flex gap-2 w-full justify-end flex-wrap">
              {tunnel.is_running ? (
                <button
                  className="btn btn-sm btn-error btn-outline hover:btn-error"
                  onClick={(e) => {
                    e.stopPropagation();
                    handleStop();
                  }}
                  disabled={loading}
                >
                  Stop
                </button>
              ) : (
                <button
                  className="btn btn-sm btn-success btn-outline hover:btn-success"
                  onClick={(e) => {
                    e.stopPropagation();
                    handleStart();
                  }}
                  disabled={loading}
                >
                  Start
                </button>
              )}
              <button
                className="btn btn-sm btn-ghost text-error hover:bg-error/10 hover:text-error"
                onClick={(e) => {
                  e.stopPropagation();
                  handleDelete();
                }}
                disabled={loading}
              >
                Delete
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

