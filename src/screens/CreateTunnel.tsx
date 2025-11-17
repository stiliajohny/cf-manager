/**
 * Create Tunnel screen
 */
import { MobileHeader } from "../components/MobileHeader";

interface CreateTunnelProps {
  onMenuClick?: () => void;
}

export function CreateTunnel({ onMenuClick }: CreateTunnelProps) {
  return (
    <div>
      {onMenuClick && (
        <MobileHeader
          onMenuClick={onMenuClick}
          title="Create Tunnel"
          subtitle="Set up a new Cloudflare tunnel to connect your local services"
        />
      )}
      <div className="mb-6 sm:mb-8 hidden lg:block">
        <h1 className="text-4xl font-bold mb-2">Create Tunnel</h1>
        <p className="text-base-content/60 text-sm">
          Set up a new Cloudflare tunnel to connect your local services
        </p>
      </div>

      <form className="max-w-2xl space-y-6">
        {/* Basic Information Section */}
        <div className="card bg-base-100 shadow-md border border-base-300">
          <div className="card-body p-6">
            <div className="flex items-center gap-3 mb-6">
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
                    d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
                  />
                </svg>
              </div>
              <div>
                <h2 className="card-title text-xl mb-0">Basic Information</h2>
                <p className="text-sm text-base-content/60 font-normal">
                  Configure the tunnel name and local service details
                </p>
              </div>
            </div>

            <div className="space-y-5">
              <div className="form-control">
                <label className="label pb-2">
                  <span className="label-text font-medium">
                    Tunnel Name
                    <span className="text-error ml-1">*</span>
                  </span>
                </label>
                <input
                  type="text"
                  className="input input-bordered focus:input-primary transition-colors duration-200 w-full"
                  placeholder="my-tunnel"
                  required
                />
                <label className="label pt-1.5">
                  <span className="label-text-alt text-base-content/60">
                    A unique name to identify this tunnel
                  </span>
                </label>
              </div>

              <div className="grid grid-cols-1 sm:grid-cols-2 gap-5">
                <div className="form-control">
                  <label className="label pb-2">
                    <span className="label-text font-medium">Local Host</span>
                  </label>
                  <input
                    type="text"
                    className="input input-bordered focus:input-primary transition-colors duration-200 w-full"
                    placeholder="localhost"
                  />
                  <label className="label pt-1.5">
                    <span className="label-text-alt text-base-content/60">
                      Host address
                    </span>
                  </label>
                </div>

                <div className="form-control">
                  <label className="label pb-2">
                    <span className="label-text font-medium">Local Port</span>
                  </label>
                  <input
                    type="text"
                    className="input input-bordered focus:input-primary transition-colors duration-200 w-full"
                    placeholder="3000"
                    inputMode="numeric"
                    pattern="[0-9]*"
                  />
                  <label className="label pt-1.5">
                    <span className="label-text-alt text-base-content/60">
                      Port number (1-65535)
                    </span>
                  </label>
                </div>
              </div>
            </div>
          </div>
        </div>

        {/* Domain Configuration Section */}
        <div className="card bg-base-100 shadow-md border border-base-300">
          <div className="card-body p-6">
            <div className="flex items-center gap-3 mb-6">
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
                    d="M21 12a9 9 0 01-9 9m9-9a9 9 0 00-9-9m9 9H3m9 9a9 9 0 01-9-9m9 9c1.657 0 3-4.03 3-9s-1.343-9-3-9m0 18c-1.657 0-3-4.03-3-9s1.343-9 3-9m-9 9a9 9 0 019-9"
                  />
                </svg>
              </div>
              <div>
                <h2 className="card-title text-xl mb-0">Domain Configuration</h2>
                <p className="text-sm text-base-content/60 font-normal">
                  Assign a custom domain to your tunnel
                </p>
              </div>
            </div>

            <div className="space-y-5">
              <div className="form-control">
                <label className="label pb-2">
                  <span className="label-text font-medium">Domain</span>
                </label>
                <select className="select select-bordered focus:select-primary transition-colors duration-200 w-full">
                  <option value="">Select a domain (optional)...</option>
                </select>
                <label className="label pt-1.5">
                  <span className="label-text-alt text-base-content/60">
                    Optional: Select a domain to create a custom hostname for your tunnel
                  </span>
                </label>
              </div>

              <div className="form-control">
                <label className="label pb-2">
                  <span className="label-text font-medium">Subdomain</span>
                </label>
                <input
                  type="text"
                  className="input input-bordered focus:input-primary transition-colors duration-200 w-full"
                  placeholder="api"
                />
                <label className="label pt-1.5">
                  <span className="label-text-alt text-base-content/60">
                    Optional: Enter a subdomain to create a custom hostname
                  </span>
                </label>
              </div>
            </div>
          </div>
        </div>

        {/* Tunnel Options Section */}
        <div className="card bg-base-100 shadow-md border border-base-300">
          <div className="card-body p-6">
            <div className="flex items-center gap-3 mb-6">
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
              <div>
                <h2 className="card-title text-xl mb-0">Tunnel Options</h2>
                <p className="text-sm text-base-content/60 font-normal">
                  Configure how the tunnel should be started
                </p>
              </div>
            </div>

            <div className="space-y-5">
              <div className="form-control">
                <label className="label cursor-pointer justify-start gap-4">
                  <input
                    type="checkbox"
                    className="checkbox checkbox-primary"
                  />
                  <div className="label-text">
                    <div className="font-medium">Automatically start tunnel after creation</div>
                    <div className="text-sm text-base-content/60 font-normal mt-1">
                      The tunnel will be started immediately using the cloudflared command.
                    </div>
                  </div>
                </label>
              </div>
            </div>
          </div>
        </div>

        {/* Action Buttons */}
        <div className="flex flex-col sm:flex-row gap-3 sm:justify-end pt-2">
          <button
            type="button"
            className="btn btn-ghost order-2 sm:order-1"
          >
            Cancel
          </button>
          <button
            type="submit"
            className="btn btn-primary min-w-[160px] order-1 sm:order-2"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              className="h-5 w-5"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth="2"
                d="M12 4v16m8-8H4"
              />
            </svg>
            Create Tunnel
          </button>
        </div>
      </form>
    </div>
  );
}

