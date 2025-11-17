/**
 * Zone selector dropdown component with search
 */
import { useState, useMemo } from "react";
import type { CloudflareZone } from "../lib/types";

interface ZoneSelectorProps {
  zones: CloudflareZone[];
  selectedZone: string;
  onZoneChange: (zoneId: string) => void;
  tunnels?: Array<{ domain?: string }>;
  showAllOption?: boolean;
  showNoneOption?: boolean;
}

export function ZoneSelector({
  zones,
  selectedZone,
  onZoneChange,
  tunnels = [],
  showAllOption = true,
  showNoneOption = true,
}: ZoneSelectorProps) {
  const [searchQuery, setSearchQuery] = useState("");
  const [isOpen, setIsOpen] = useState(false);

  // Filter zones based on search query
  const filteredZones = useMemo(() => {
    if (!searchQuery) return zones;
    const query = searchQuery.toLowerCase();
    return zones.filter((zone) => zone.name.toLowerCase().includes(query));
  }, [zones, searchQuery]);

  // Get display text for selected zone
  const getDisplayText = () => {
    if (selectedZone === "all") return "All Domains";
    if (selectedZone === "none") return "No Domain";
    const zone = zones.find((z) => z.id === selectedZone);
    return zone ? zone.name : "Select a domain...";
  };

  // Get tunnel count for a zone
  const getZoneTunnelCount = (zoneName: string) => {
    return tunnels.filter((t) => t.domain === zoneName).length;
  };

  const handleSelect = (zoneId: string) => {
    onZoneChange(zoneId);
    setIsOpen(false);
    setSearchQuery("");
  };

  return (
    <div className="form-control w-full max-w-xs relative">
      <label className="label pb-2">
        <span className="label-text font-medium text-sm">Filter by Domain</span>
      </label>
      <div className="relative">
        <button
          type="button"
          className="select select-bordered w-full focus:select-primary transition-colors duration-200 text-sm text-left flex items-center justify-between"
          onClick={() => setIsOpen(!isOpen)}
        >
          <span className="truncate">{getDisplayText()}</span>
          <svg
            xmlns="http://www.w3.org/2000/svg"
            className={`h-4 w-4 transition-transform ${isOpen ? "rotate-180" : ""}`}
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M19 9l-7 7-7-7"
            />
          </svg>
        </button>

        {isOpen && (
          <div className="absolute z-50 w-full mt-1 bg-base-100 border border-base-300 rounded-lg shadow-lg max-h-96 overflow-hidden">
            {/* Search input */}
            <div className="p-2 border-b border-base-300">
              <input
                type="text"
                placeholder="Search domains..."
                className="input input-bordered input-sm w-full"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                onClick={(e) => e.stopPropagation()}
                onFocus={(e) => e.stopPropagation()}
              />
            </div>

            {/* Options list */}
            <div className="overflow-y-auto max-h-80">
              {showAllOption && (
                <button
                  type="button"
                  className={`w-full text-left px-4 py-2 hover:bg-base-200 transition-colors ${
                    selectedZone === "all" ? "bg-primary text-primary-content" : ""
                  }`}
                  onClick={() => handleSelect("all")}
                >
                  <div className="flex items-center justify-between">
                    <span>All Domains</span>
                    <span className="badge badge-sm bg-base-content/20">
                      {tunnels.length}
                    </span>
                  </div>
                </button>
              )}

              {filteredZones.length > 0 ? (
                filteredZones.map((zone) => {
                  const count = getZoneTunnelCount(zone.name);
                  return (
                    <button
                      key={zone.id}
                      type="button"
                      className={`w-full text-left px-4 py-2 hover:bg-base-200 transition-colors ${
                        selectedZone === zone.id ? "bg-primary text-primary-content" : ""
                      }`}
                      onClick={() => handleSelect(zone.id)}
                    >
                      <div className="flex items-center justify-between">
                        <span className="truncate">{zone.name}</span>
                        {count > 0 && (
                          <span className="badge badge-sm bg-base-content/20 ml-2">
                            {count}
                          </span>
                        )}
                      </div>
                    </button>
                  );
                })
              ) : (
                <div className="px-4 py-2 text-sm text-base-content/60">
                  No domains found
                </div>
              )}

              {showNoneOption &&
                tunnels.filter((t) => !t.domain).length > 0 && (
                  <button
                    type="button"
                    className={`w-full text-left px-4 py-2 hover:bg-base-200 transition-colors border-t border-base-300 ${
                      selectedZone === "none" ? "bg-primary text-primary-content" : ""
                    }`}
                    onClick={() => handleSelect("none")}
                  >
                    <div className="flex items-center justify-between">
                      <span>No Domain</span>
                      <span className="badge badge-sm bg-base-content/20">
                        {tunnels.filter((t) => !t.domain).length}
                      </span>
                    </div>
                  </button>
                )}
            </div>
          </div>
        )}
      </div>

      {/* Overlay to close dropdown when clicking outside */}
      {isOpen && (
        <div
          className="fixed inset-0 z-40"
          onClick={() => {
            setIsOpen(false);
            setSearchQuery("");
          }}
        />
      )}
    </div>
  );
}

