/**
 * Dashboard screen
 */
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { useAuthStore } from "../stores/authStore";
import { useTunnelStore } from "../stores/tunnelStore";
import { AccountSelector } from "../components/AccountSelector";
import { TunnelCard } from "../components/TunnelCard";
import { LoadingSpinner } from "../components/LoadingSpinner";
import { ErrorAlert } from "../components/ErrorAlert";
import { MobileHeader } from "../components/MobileHeader";
import { ZoneSelector } from "../components/ZoneSelector";

interface DashboardProps {
  onMenuClick?: () => void;
}

export function Dashboard({ onMenuClick }: DashboardProps) {
  const navigate = useNavigate();
  const { isAuthenticated, selectedAccount, zones, loadZones, error: authError, setError: setAuthError } = useAuthStore();
  const {
    tunnels,
    fetchTunnels,
    loading,
    error: tunnelError,
    setError: setTunnelError,
    selectedTunnels,
    toggleTunnelSelection,
    clearSelection,
    startTunnel,
    stopTunnel,
    deleteTunnel,
  } = useTunnelStore();
  const [selectionMode, setSelectionMode] = useState(false);
  const [selectedZone, setSelectedZone] = useState<string>("all");
  const [currentPage, setCurrentPage] = useState(1);

  useEffect(() => {
    if (!isAuthenticated) {
      navigate("/auth");
      return;
    }
    if (selectedAccount) {
      // Always fetch tunnels - this is independent of zones
      fetchTunnels();
    }
  }, [isAuthenticated, selectedAccount, navigate, fetchTunnels]);

  // Load zones when account changes (separate effect to avoid blocking tunnel fetch)
  useEffect(() => {
    if (selectedAccount) {
      // Clear previous zone errors when account changes
      setAuthError(null);
      loadZones(selectedAccount.id).catch((error) => {
        // Error is already handled in the store
        console.error("Failed to load zones:", error);
      });
    }
  }, [selectedAccount, loadZones, setAuthError]);

  // Filter tunnels by zone
  const filteredTunnels = tunnels.filter((tunnel) => {
    if (selectedZone === "all") return true;
    if (selectedZone === "none") return !tunnel.domain;
    // Match tunnel domain to zone name
    const zone = zones.find((z) => z.id === selectedZone);
    return zone && tunnel.domain === zone.name;
  });

  // Reset pagination when zone changes
  useEffect(() => {
    setCurrentPage(1);
  }, [selectedZone]);
  const tunnelsPerPage = 12;
  const totalPages = Math.ceil(filteredTunnels.length / tunnelsPerPage);
  const paginatedTunnels = filteredTunnels.slice(
    (currentPage - 1) * tunnelsPerPage,
    currentPage * tunnelsPerPage
  );

  const handleBulkStart = async () => {
    for (const tunnelId of selectedTunnels) {
      try {
        await startTunnel(tunnelId);
      } catch (error) {
        console.error(`Failed to start tunnel ${tunnelId}:`, error);
      }
    }
    clearSelection();
    setSelectionMode(false);
  };

  const handleBulkStop = async () => {
    for (const tunnelId of selectedTunnels) {
      try {
        await stopTunnel(tunnelId);
      } catch (error) {
        console.error(`Failed to stop tunnel ${tunnelId}:`, error);
      }
    }
    clearSelection();
    setSelectionMode(false);
  };

  const handleBulkDelete = async () => {
    if (confirm(`Are you sure you want to delete ${selectedTunnels.size} tunnel(s)?`)) {
      for (const tunnelId of selectedTunnels) {
        try {
          await deleteTunnel(tunnelId);
        } catch (error) {
          console.error(`Failed to delete tunnel ${tunnelId}:`, error);
        }
      }
      clearSelection();
      setSelectionMode(false);
    }
  };

  const handleRefresh = async () => {
    if (!selectedAccount) {
      setTunnelError("Cannot refresh: No account selected. Please select an account from the dropdown.");
      return;
    }

    // Clear previous errors
    setTunnelError(null);
    setAuthError(null);

    try {
      // Refresh both in parallel - errors will be handled by their respective stores
      await Promise.all([
        fetchTunnels(),
        loadZones(selectedAccount.id),
      ]);
    } catch (error) {
      // Individual errors are already handled in the stores
      console.error("Refresh completed with errors:", error);
    }
  };

  if (!isAuthenticated) {
    return null;
  }

  return (
    <div className="page-enter">
      {onMenuClick && (
        <MobileHeader
          onMenuClick={onMenuClick}
          title="Dashboard"
          subtitle="Manage your Cloudflare tunnels"
        />
      )}
      <div className="flex flex-col lg:flex-row lg:justify-between lg:items-start gap-4 mb-6 sm:mb-8">
        <div className="flex-1 hidden lg:block">
          <h1 className="text-4xl font-bold mb-2">Dashboard</h1>
          <p className="text-base-content/60 text-sm">
            Manage your Cloudflare tunnels
          </p>
        </div>
        <div className="flex flex-col sm:flex-row gap-3 items-stretch sm:items-center w-full lg:w-auto">
          <AccountSelector />
        </div>
      </div>

      {!selectedAccount && (
        <div className="alert alert-warning shadow-md mb-4">
          <svg
            xmlns="http://www.w3.org/2000/svg"
            className="stroke-current shrink-0 h-5 w-5"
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
            <h3 className="font-bold">No Account Selected</h3>
            <div className="text-sm">Please select an account from the dropdown above to view tunnels and zones.</div>
          </div>
        </div>
      )}

      {tunnelError && (
        <ErrorAlert 
          title="Tunnel Error" 
          message={tunnelError} 
          onDismiss={() => setTunnelError(null)} 
        />
      )}
      {authError && (
        <ErrorAlert 
          title="Zone Error" 
          message={authError} 
          onDismiss={() => setAuthError(null)} 
        />
      )}

      {/* Zone Filter Section */}
      <div className="mb-4 sm:mb-6">
        <ZoneSelector
          zones={zones}
          selectedZone={selectedZone}
          onZoneChange={setSelectedZone}
          tunnels={tunnels}
          showAllOption={true}
          showNoneOption={tunnels.filter((t) => !t.domain).length > 0}
        />
      </div>

      {/* Toolbar with Actions */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-4 sm:mb-6 pb-4 border-b border-base-300">
        <div className="flex items-center gap-2">
          {selectionMode ? (
            <>
              <span className="text-sm font-medium text-base-content/70">
                {selectedTunnels.size} selected
              </span>
              <div className="divider divider-horizontal"></div>
              <button
                className="btn btn-sm btn-success btn-outline hover:btn-success"
                onClick={handleBulkStart}
                disabled={selectedTunnels.size === 0 || loading}
              >
                Start
              </button>
              <button
                className="btn btn-sm btn-warning btn-outline hover:btn-warning"
                onClick={handleBulkStop}
                disabled={selectedTunnels.size === 0 || loading}
              >
                Stop
              </button>
              <button
                className="btn btn-sm btn-error btn-outline hover:btn-error"
                onClick={handleBulkDelete}
                disabled={selectedTunnels.size === 0 || loading}
              >
                Delete
              </button>
              <button
                className="btn btn-sm btn-ghost"
                onClick={() => {
                  clearSelection();
                  setSelectionMode(false);
                }}
              >
                Cancel
              </button>
            </>
          ) : (
            <button
              className="btn btn-sm btn-outline"
              onClick={() => setSelectionMode(true)}
            >
              Select Multiple
            </button>
          )}
        </div>
        <div className="flex items-center gap-2">
          <button
            className="btn btn-sm btn-outline"
            onClick={handleRefresh}
            disabled={loading || !selectedAccount}
            title={!selectedAccount ? "Please select an account first" : "Refresh tunnels and zones"}
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              className={`h-4 w-4 ${loading ? "animate-spin" : ""}`}
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
              />
            </svg>
            Refresh
          </button>
        </div>
      </div>

      {loading ? (
        <LoadingSpinner />
      ) : paginatedTunnels.length === 0 ? (
        <div className="text-center py-16 px-4">
          <div className="inline-flex items-center justify-center w-24 h-24 rounded-2xl bg-gradient-to-br from-primary/10 to-secondary/10 mb-6 relative">
            <svg
              xmlns="http://www.w3.org/2000/svg"
              className="h-12 w-12 text-primary"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              strokeWidth={1.5}
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                d="M13.5 16.875h3.375m0 0h3.375m-3.375 0V13.5m0 3.375v3.375M6 10.5h2.25a2.25 2.25 0 002.25-2.25V6a2.25 2.25 0 00-2.25-2.25H6A2.25 2.25 0 003.75 6v2.25A2.25 2.25 0 006 10.5zm0 9.75h2.25A2.25 2.25 0 0010.5 18v-2.25a2.25 2.25 0 00-2.25-2.25H6a2.25 2.25 0 00-2.25 2.25V18A2.25 2.25 0 006 20.25zm9.75-9.75H18a2.25 2.25 0 002.25-2.25V6A2.25 2.25 0 0018 3.75h-2.25A2.25 2.25 0 0013.5 6v2.25a2.25 2.25 0 002.25 2.25z"
              />
            </svg>
            <div className="absolute -top-1 -right-1 w-6 h-6 bg-secondary rounded-full flex items-center justify-center">
              <svg
                xmlns="http://www.w3.org/2000/svg"
                className="h-4 w-4 text-secondary-content"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
                strokeWidth={2.5}
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  d="M12 4.5v15m7.5-7.5h-15"
                />
              </svg>
            </div>
          </div>
          <h3 className="text-2xl font-bold mb-3">
            {selectedZone === "all" 
              ? "No tunnels yet" 
              : "No tunnels found"}
          </h3>
          <p className="text-base-content/70 mb-8 max-w-md mx-auto text-base leading-relaxed">
            {selectedZone === "all" 
              ? "Create your first Cloudflare tunnel to securely connect your local services to the internet. It only takes a few clicks to get started."
              : "No tunnels match the selected zone filter. Try selecting a different zone or create a new tunnel."}
          </p>
          {selectedZone === "all" ? (
            <button
              className="btn btn-primary btn-lg gap-2 shadow-lg hover:shadow-xl transition-all duration-200"
              onClick={() => navigate("/create")}
            >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                className="h-5 w-5"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
                strokeWidth={2}
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  d="M12 4.5v15m7.5-7.5h-15"
                />
              </svg>
              Create Your First Tunnel
            </button>
          ) : (
            <div className="flex flex-col sm:flex-row gap-3 justify-center">
              <button
                className="btn btn-outline"
                onClick={() => setSelectedZone("all")}
              >
                View All Tunnels
              </button>
              <button
                className="btn btn-primary gap-2"
                onClick={() => navigate("/create")}
              >
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  className="h-5 w-5"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                  strokeWidth={2}
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    d="M12 4.5v15m7.5-7.5h-15"
                  />
                </svg>
                Create New Tunnel
              </button>
            </div>
          )}
        </div>
      ) : (
        <>
          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4 sm:gap-6">
            {paginatedTunnels.map((tunnel) => (
              <TunnelCard
                key={tunnel.id}
                tunnel={tunnel}
                isSelected={selectedTunnels.has(tunnel.id)}
                onSelect={toggleTunnelSelection}
                selectionMode={selectionMode}
              />
            ))}
          </div>

          {totalPages > 1 && (
            <div className="flex justify-center mt-8">
              <div className="join shadow-md">
                <button
                  className="join-item btn btn-outline"
                  onClick={() => setCurrentPage((p) => Math.max(1, p - 1))}
                  disabled={currentPage === 1}
                >
                  «
                </button>
                <button className="join-item btn btn-outline pointer-events-none">
                  Page {currentPage} of {totalPages}
                </button>
                <button
                  className="join-item btn btn-outline"
                  onClick={() => setCurrentPage((p) => Math.min(totalPages, p + 1))}
                  disabled={currentPage === totalPages}
                >
                  »
                </button>
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}

