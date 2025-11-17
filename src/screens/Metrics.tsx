/**
 * Metrics screen
 */
import { useEffect, useState, useMemo } from "react";
import { useNavigate } from "react-router-dom";
import { useAuthStore } from "../stores/authStore";
import { useTunnelStore } from "../stores/tunnelStore";
import { getZoneMetrics } from "../lib/api";
import { LoadingSpinner } from "../components/LoadingSpinner";
import { ErrorAlert } from "../components/ErrorAlert";
import { MobileHeader } from "../components/MobileHeader";
import { ZoneSelector } from "../components/ZoneSelector";
import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from "recharts";

interface MetricsProps {
  onMenuClick?: () => void;
}

export function Metrics({ onMenuClick }: MetricsProps) {
  const navigate = useNavigate();
  const { isAuthenticated, selectedAccount, credentials, zones, loadZones, error: authError, setError: setAuthError } = useAuthStore();
  const { tunnels, fetchTunnels, loading, error, setError } = useTunnelStore();
  const [selectedZone, setSelectedZone] = useState<string>("all");
  const [timeInterval, setTimeInterval] = useState<"24h" | "7d" | "30d">("24h");
  const [metrics, setMetrics] = useState<Record<string, any>>({});
  const [loadingMetrics, setLoadingMetrics] = useState(false);

  useEffect(() => {
    if (!isAuthenticated) {
      navigate("/auth");
      return;
    }
    if (selectedAccount) {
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

  // Get selected zones for metrics
  const selectedZonesForMetrics = useMemo(() => {
    if (selectedZone === "all") {
      return zones; // Show metrics for all zones
    } else if (selectedZone === "none") {
      return []; // No zones selected
    } else {
      const zone = zones.find((z) => z.id === selectedZone);
      return zone ? [zone] : [];
    }
  }, [selectedZone, zones]);

  useEffect(() => {
    if (selectedZonesForMetrics.length > 0 && credentials) {
      loadMetrics();
    } else {
      // Clear metrics if no zones selected
      setMetrics({});
    }
  }, [selectedZonesForMetrics, credentials, timeInterval]);

  const loadMetrics = async () => {
    if (!credentials) return;

    setLoadingMetrics(true);
    const metricsData: Record<string, any> = {};

    // Load metrics for selected zones (domains)
    for (const zone of selectedZonesForMetrics) {
      try {
        console.log(`Loading metrics for zone: ${zone.name} (${zone.id}) with interval: ${timeInterval}`);
        const zoneMetrics = await getZoneMetrics(
          credentials,
          zone.id,
          timeInterval
        );
        console.log(`Successfully loaded metrics for zone ${zone.name}:`, zoneMetrics);
        metricsData[zone.id] = zoneMetrics;
      } catch (error) {
        console.error(`Failed to load metrics for zone ${zone.name} (${zone.id}):`, error);
        // Store error in metrics data so we can display it
        metricsData[zone.id] = {
          error: error instanceof Error ? error.message : String(error),
          requests: 0,
          data_in_mb: 0,
          data_out_mb: 0,
          errors: 0,
        };
      }
    }

    console.log("Final metrics data:", metricsData);
    setMetrics(metricsData);
    setLoadingMetrics(false);
  };

  // Prepare time series chart data
  const timeSeriesData = useMemo(() => {
    const timeMap = new Map<string, {
      date: string;
      requests: number;
      cached: number;
      dataIn: number;
      dataOut: number;
      uniqueVisitors: number;
    }>();

    selectedZonesForMetrics.forEach((zone) => {
      const zoneMetrics = metrics[zone.id];
      if (!zoneMetrics || zoneMetrics.error) return;

      // Use timeseries data if available, otherwise create a single point
      if (zoneMetrics.timeseries && zoneMetrics.timeseries.length > 0) {
        zoneMetrics.timeseries.forEach((point) => {
          const dateKey = point.date;
          const existing = timeMap.get(dateKey) || {
            date: dateKey,
            requests: 0,
            cached: 0,
            dataIn: 0,
            dataOut: 0,
            uniqueVisitors: 0,
          };
          // Ensure all values are numbers (not undefined/null)
          existing.requests += Number(point.requests) || 0;
          existing.cached += Number(point.cached_requests) || 0;
          // Note: Cloudflare GraphQL API doesn't separate data in/out in httpRequests1hGroups/httpRequests1dGroups
          // Both dataIn and dataOut use total bytes as an approximation
          const bytesInMB = (Number(point.bytes) || 0) / 1_048_576.0; // Convert to MB
          existing.dataIn += bytesInMB;
          existing.dataOut += bytesInMB;
          // For unique visitors, use max to avoid double counting across zones
          existing.uniqueVisitors = Math.max(existing.uniqueVisitors, Number(point.uniques) || 0);
          timeMap.set(dateKey, existing);
        });
      } else {
        // Fallback: create aggregate point if no timeseries
        const date = new Date().toISOString().split('T')[0];
        const existing = timeMap.get(date) || {
          date,
          requests: 0,
          cached: 0,
          dataIn: 0,
          dataOut: 0,
          uniqueVisitors: 0,
        };
        // Ensure all values are numbers
        existing.requests += Number(zoneMetrics.requests) || 0;
        existing.cached += Number(zoneMetrics.cached_requests) || 0;
        existing.dataIn += Number(zoneMetrics.data_in_mb) || 0;
        existing.dataOut += Number(zoneMetrics.data_out_mb) || 0;
        existing.uniqueVisitors = Math.max(existing.uniqueVisitors, Number(zoneMetrics.unique_visitors) || 0);
        timeMap.set(date, existing);
      }
    });

    // Sort by date - ensure proper date parsing for sorting
    // Also ensure all numeric values are properly set (no undefined/null)
    const sortedData = Array.from(timeMap.values())
      .map(item => ({
        ...item,
        requests: Number(item.requests) || 0,
        cached: Number(item.cached) || 0,
        dataIn: Number(item.dataIn) || 0,
        dataOut: Number(item.dataOut) || 0,
        uniqueVisitors: Number(item.uniqueVisitors) || 0,
      }))
      .filter(item => item.date) // Filter out items with empty dates
      .sort((a, b) => {
        const dateA = new Date(a.date).getTime();
        const dateB = new Date(b.date).getTime();
        // Handle invalid dates
        if (isNaN(dateA) || isNaN(dateB)) {
          return a.date.localeCompare(b.date); // Fallback to string comparison
        }
        return dateA - dateB;
      });
    
    // Debug: Log data structure to verify it's correct
    if (sortedData.length > 0) {
      console.log('Time series data sample:', sortedData.slice(0, 3));
      console.log('Total data points:', sortedData.length);
    }
    
    return sortedData;
  }, [selectedZonesForMetrics, metrics]);

  // Format date for display
  const formatDate = (dateStr: string) => {
    if (!dateStr) return '';
    
    const date = new Date(dateStr);
    // Check if date is valid
    if (isNaN(date.getTime())) {
      console.warn('Invalid date string:', dateStr);
      return dateStr; // Return original string if invalid
    }
    
    if (timeInterval === "24h") {
      // For hourly data, show time
      return date.toLocaleString('en-US', { 
        month: 'short', 
        day: 'numeric', 
        hour: 'numeric',
        minute: '2-digit',
        hour12: true
      });
    } else if (timeInterval === "7d") {
      // For 7 days, show day and date
      return date.toLocaleDateString('en-US', { 
        weekday: 'short',
        month: 'short', 
        day: 'numeric' 
      });
    } else {
      // For 30 days, show date
      return date.toLocaleDateString('en-US', { 
        month: 'short', 
        day: 'numeric' 
      });
    }
  };

  // Calculate aggregated metrics from time series data
  const aggregated = timeSeriesData.reduce(
    (acc, curr) => ({
      requests: acc.requests + curr.requests,
      dataIn: acc.dataIn + curr.dataIn,
      dataOut: acc.dataOut + curr.dataOut,
      errors: 0, // Errors not available in current implementation
      cached: acc.cached + curr.cached,
      uniqueVisitors: Math.max(acc.uniqueVisitors, curr.uniqueVisitors),
    }),
    { requests: 0, dataIn: 0, dataOut: 0, errors: 0, cached: 0, uniqueVisitors: 0 }
  );
  
  const cachedPercent = aggregated.requests > 0 
    ? (aggregated.cached / aggregated.requests) * 100 
    : 0;

  if (!isAuthenticated) {
    return null;
  }

  return (
    <div className="w-full overflow-x-hidden">
      {onMenuClick && (
        <MobileHeader
          onMenuClick={onMenuClick}
          title="Metrics"
          subtitle="View performance metrics and analytics for your tunnels"
        />
      )}
      <div className="mb-6 sm:mb-8 hidden lg:block">
        <h1 className="text-3xl sm:text-4xl font-bold mb-2">Metrics</h1>
        <p className="text-base-content/60 text-sm">
          View performance metrics and analytics for your tunnels
        </p>
      </div>

      {error && <ErrorAlert message={error} onDismiss={() => setError(null)} />}
      {authError && (
        <ErrorAlert 
          title="Zone Error" 
          message={authError} 
          onDismiss={() => setAuthError(null)} 
        />
      )}
      {Object.values(metrics).some((m: any) => m?.error) && (
        <ErrorAlert 
          title="Metrics Error" 
          message={`Failed to load metrics for some zones. Check console for details.`} 
          onDismiss={() => {
            // Clear error metrics
            setMetrics((prev) => {
              const updated = { ...prev };
              Object.keys(updated).forEach((key) => {
                if (updated[key]?.error) {
                  delete updated[key];
                }
              });
              return updated;
            });
          }} 
        />
      )}

      {/* Time Interval Selector */}
      <div className="mb-4 sm:mb-6 flex flex-col gap-3">
        <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
          <div className="flex flex-col sm:flex-row sm:items-center gap-2">
            <span className="text-sm font-medium text-base-content/70">Time Range:</span>
            <div className="btn-group flex-wrap">
              <button
                className={`btn btn-sm ${timeInterval === "24h" ? "btn-primary" : "btn-outline"}`}
                onClick={() => setTimeInterval("24h")}
              >
                24 Hours
              </button>
              <button
                className={`btn btn-sm ${timeInterval === "7d" ? "btn-primary" : "btn-outline"}`}
                onClick={() => setTimeInterval("7d")}
              >
                7 Days
              </button>
              <button
                className={`btn btn-sm ${timeInterval === "30d" ? "btn-primary" : "btn-outline"}`}
                onClick={() => setTimeInterval("30d")}
              >
                30 Days
              </button>
            </div>
          </div>
          {selectedZone !== "all" && (
            <div className="text-sm text-base-content/60">
              Showing metrics for: <span className="font-medium">
                {selectedZone === "none" 
                  ? "No Domain" 
                  : zones.find(z => z.id === selectedZone)?.name || "Selected Zone"}
              </span>
            </div>
          )}
        </div>
      </div>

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

      {loading || loadingMetrics ? (
        <LoadingSpinner />
      ) : (
        <>
          <div className={`grid grid-cols-1 sm:grid-cols-2 ${aggregated.uniqueVisitors > 0 || aggregated.cached > 0 ? 'lg:grid-cols-3 xl:grid-cols-5' : 'lg:grid-cols-2 xl:grid-cols-4'} gap-3 sm:gap-4 mb-6 sm:mb-8`}>
            {aggregated.uniqueVisitors > 0 && (
              <div className="stat bg-base-100 shadow-md border border-base-300 rounded-lg p-4 sm:p-5">
                <div className="stat-figure text-info">
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    fill="none"
                    viewBox="0 0 24 24"
                    className="inline-block w-8 h-8 stroke-current"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth="2"
                      d="M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z"
                    ></path>
                  </svg>
                </div>
                <div className="stat-title">Unique Visitors</div>
                <div className="stat-value text-info text-2xl">
                  {aggregated.uniqueVisitors.toLocaleString()}
                </div>
              </div>
            )}
            <div className="stat bg-base-100 shadow-md border border-base-300 rounded-lg p-4 sm:p-5">
              <div className="stat-figure text-primary">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  fill="none"
                  viewBox="0 0 24 24"
                  className="inline-block w-8 h-8 stroke-current"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
                  ></path>
                </svg>
              </div>
              <div className="stat-title">Total Requests</div>
              <div className="stat-value text-primary text-2xl">
                {aggregated.requests.toLocaleString()}
              </div>
            </div>
            {aggregated.cached > 0 && (
              <div className="stat bg-base-100 shadow-md border border-base-300 rounded-lg p-4 sm:p-5">
                <div className="stat-figure text-secondary">
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    fill="none"
                    viewBox="0 0 24 24"
                    className="inline-block w-8 h-8 stroke-current"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth="2"
                      d="M5 13l4 4L19 7"
                    ></path>
                  </svg>
                </div>
                <div className="stat-title">Percent Cached</div>
                <div className="stat-value text-secondary text-2xl">
                  {cachedPercent.toFixed(2)}%
                </div>
              </div>
            )}
            
            <div className="stat bg-base-100 shadow-md border border-base-300 rounded-lg p-4 sm:p-5">
              <div className="stat-figure text-success">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  fill="none"
                  viewBox="0 0 24 24"
                  className="inline-block w-8 h-8 stroke-current"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M4 7v10c0 2.21 3.582 4 8 4s8-1.79 8-4V7M4 7c0 2.21 3.582 4 8 4s8-1.79 8-4M4 7c0-2.21 3.582-4 8-4s8 1.79 8 4"
                  ></path>
                </svg>
              </div>
              <div className="stat-title">Data In</div>
              <div className="stat-value text-success text-2xl">
                {aggregated.dataIn.toFixed(2)} MB
              </div>
            </div>
            
            <div className="stat bg-base-100 shadow-md border border-base-300 rounded-lg p-4 sm:p-5">
              <div className="stat-figure text-warning">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  fill="none"
                  viewBox="0 0 24 24"
                  className="inline-block w-8 h-8 stroke-current"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M5 12h14M5 12a2 2 0 01-2-2V6a2 2 0 012-2h14a2 2 0 012 2v4a2 2 0 01-2 2M5 12a2 2 0 00-2 2v4a2 2 0 002 2h14a2 2 0 002-2v-4a2 2 0 00-2-2m-2-4h.01M17 16h.01"
                  ></path>
                </svg>
              </div>
              <div className="stat-title">Data Out</div>
              <div className="stat-value text-warning text-2xl">
                {aggregated.dataOut.toFixed(2)} MB
              </div>
            </div>
            
            <div className="stat bg-base-100 shadow-md border border-base-300 rounded-lg p-4 sm:p-5">
              <div className="stat-figure text-error">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  fill="none"
                  viewBox="0 0 24 24"
                  className="inline-block w-8 h-8 stroke-current"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"
                  ></path>
                </svg>
              </div>
              <div className="stat-title">Total Errors</div>
              <div className="stat-value text-error text-2xl">
                {aggregated.errors.toLocaleString()}
              </div>
            </div>
          </div>

          {timeSeriesData.length > 0 ? (
            <div className="space-y-4 sm:space-y-6">
              <div className="card bg-base-100 shadow-md border border-base-300">
                <div className="card-body p-4 sm:p-6">
                  <h2 className="card-title mb-4 text-lg sm:text-xl">Requests Over Time</h2>
                  <div className="h-64 sm:h-80 w-full" style={{ minHeight: '300px' }}>
                    <ResponsiveContainer width="100%" height="100%" minWidth={300}>
                      <LineChart 
                        data={timeSeriesData} 
                        margin={{ top: 5, right: 10, left: 0, bottom: 5 }}
                        syncId="metrics-charts"
                      >
                        <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--bc) / 0.1)" />
                        <XAxis 
                          dataKey="date" 
                          tick={{ fill: "hsl(var(--bc) / 0.7)", fontSize: 11 }}
                          tickFormatter={formatDate}
                          angle={-45}
                          textAnchor="end"
                          height={60}
                          interval="preserveStartEnd"
                        />
                        <YAxis 
                          tick={{ fill: "hsl(var(--bc) / 0.7)", fontSize: 11 }}
                          width={60}
                        />
                        <Tooltip 
                          contentStyle={{
                            backgroundColor: "hsl(var(--b1))",
                            border: "1px solid hsl(var(--bc) / 0.2)",
                            borderRadius: "8px",
                          }}
                          labelFormatter={(label) => `Date: ${formatDate(label)}`}
                        />
                        <Legend wrapperStyle={{ fontSize: "12px" }} />
                        <Line 
                          type="monotone"
                          dataKey="requests" 
                          stroke="#3b82f6" 
                          strokeWidth={3}
                          dot={{ r: 4, fill: "#3b82f6" }}
                          activeDot={{ r: 6, fill: "#3b82f6" }}
                          connectNulls={true}
                          name="Requests"
                        />
                        <Line 
                          type="monotone"
                          dataKey="cached" 
                          stroke="#8b5cf6" 
                          strokeWidth={3}
                          dot={{ r: 4, fill: "#8b5cf6" }}
                          activeDot={{ r: 6, fill: "#8b5cf6" }}
                          connectNulls={true}
                          name="Cached Requests"
                        />
                      </LineChart>
                    </ResponsiveContainer>
                  </div>
                </div>
              </div>

              <div className="card bg-base-100 shadow-md border border-base-300">
                <div className="card-body p-4 sm:p-6">
                  <h2 className="card-title mb-4 text-lg sm:text-xl">Data Transfer Over Time (MB)</h2>
                  <div className="h-64 sm:h-80 w-full" style={{ minHeight: '300px' }}>
                    <ResponsiveContainer width="100%" height="100%" minWidth={300}>
                      <LineChart 
                        data={timeSeriesData} 
                        margin={{ top: 5, right: 10, left: 0, bottom: 5 }}
                        syncId="metrics-charts"
                      >
                        <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--bc) / 0.1)" />
                        <XAxis 
                          dataKey="date" 
                          tick={{ fill: "hsl(var(--bc) / 0.7)", fontSize: 11 }}
                          tickFormatter={formatDate}
                          angle={-45}
                          textAnchor="end"
                          height={60}
                          interval="preserveStartEnd"
                        />
                        <YAxis 
                          tick={{ fill: "hsl(var(--bc) / 0.7)", fontSize: 11 }}
                          width={60}
                        />
                        <Tooltip 
                          contentStyle={{
                            backgroundColor: "hsl(var(--b1))",
                            border: "1px solid hsl(var(--bc) / 0.2)",
                            borderRadius: "8px",
                          }}
                          labelFormatter={(label) => `Date: ${formatDate(label)}`}
                        />
                        <Legend wrapperStyle={{ fontSize: "12px" }} />
                        <Line 
                          type="monotone"
                          dataKey="dataIn" 
                          stroke="#10b981" 
                          strokeWidth={3}
                          dot={{ r: 4, fill: "#10b981" }}
                          activeDot={{ r: 6, fill: "#10b981" }}
                          connectNulls={true}
                          name="Data In (MB)"
                        />
                        <Line 
                          type="monotone"
                          dataKey="dataOut" 
                          stroke="#f59e0b" 
                          strokeWidth={3}
                          dot={{ r: 4, fill: "#f59e0b" }}
                          activeDot={{ r: 6, fill: "#f59e0b" }}
                          connectNulls={true}
                          name="Data Out (MB)"
                        />
                      </LineChart>
                    </ResponsiveContainer>
                  </div>
                </div>
              </div>

              {aggregated.uniqueVisitors > 0 && (
                <div className="card bg-base-100 shadow-md border border-base-300">
                  <div className="card-body p-4 sm:p-6">
                    <h2 className="card-title mb-4 text-lg sm:text-xl">Unique Visitors Over Time</h2>
                    <div className="h-64 sm:h-80 w-full" style={{ minHeight: '300px' }}>
                      <ResponsiveContainer width="100%" height="100%" minWidth={300}>
                        <LineChart data={timeSeriesData} margin={{ top: 5, right: 10, left: 0, bottom: 5 }}>
                          <CartesianGrid strokeDasharray="3 3" stroke="hsl(var(--bc) / 0.1)" />
                          <XAxis 
                            dataKey="date" 
                            tick={{ fill: "hsl(var(--bc) / 0.7)", fontSize: 11 }}
                            tickFormatter={formatDate}
                            angle={-45}
                            textAnchor="end"
                            height={60}
                          />
                          <YAxis 
                            tick={{ fill: "hsl(var(--bc) / 0.7)", fontSize: 11 }}
                            width={60}
                          />
                          <Tooltip 
                            contentStyle={{
                              backgroundColor: "hsl(var(--b1))",
                              border: "1px solid hsl(var(--bc) / 0.2)",
                              borderRadius: "8px",
                            }}
                            labelFormatter={(label) => `Date: ${formatDate(label)}`}
                          />
                          <Legend wrapperStyle={{ fontSize: "12px" }} />
                          <Line 
                            type="monotone"
                            dataKey="uniqueVisitors" 
                            stroke="#06b6d4" 
                            strokeWidth={3}
                            dot={{ r: 4, fill: "#06b6d4" }}
                            activeDot={{ r: 6, fill: "#06b6d4" }}
                            connectNulls={true}
                            name="Unique Visitors"
                          />
                        </LineChart>
                      </ResponsiveContainer>
                    </div>
                  </div>
                </div>
              )}
            </div>
          ) : (
            <div className="text-center py-16">
              <div className="inline-flex items-center justify-center w-20 h-20 rounded-full bg-base-200 mb-6">
                <svg
                  xmlns="http://www.w3.org/2000/svg"
                  className="h-10 w-10 text-base-content/40"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z"
                  />
                </svg>
              </div>
              <h3 className="text-xl font-semibold mb-2">No metrics available</h3>
              <p className="text-base-content/60">
                {selectedZone === "all" 
                  ? "Select a domain/zone to view metrics, or ensure you have zones configured."
                  : "Metrics will appear here once your domain starts receiving traffic."}
              </p>
            </div>
          )}
        </>
      )}
    </div>
  );
}

