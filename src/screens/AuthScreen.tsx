/**
 * Authentication screen
 */
import { useState, useEffect } from "react";
import { useNavigate } from "react-router-dom";
import { useAuthStore } from "../stores/authStore";
import { ErrorAlert } from "../components/ErrorAlert";

export function AuthScreen() {
  const navigate = useNavigate();
  const { authenticate, isAuthenticated, loading, error, setError } = useAuthStore();
  const [authMethod, setAuthMethod] = useState<"token" | "key">("token");
  const [token, setToken] = useState("");
  const [email, setEmail] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [remember, setRemember] = useState(true);
  const [credentialsLoaded, setCredentialsLoaded] = useState(false);

  useEffect(() => {
    // Redirect if already authenticated
    if (isAuthenticated) {
      navigate("/");
    }
  }, [isAuthenticated, navigate]);

  useEffect(() => {
    /**
     * Load credentials from keychain and auto-populate form fields
     * This runs once when the component mounts
     */
    const loadAndPopulateCredentials = async () => {
      if (credentialsLoaded) return; // Only run once
      
      try {
        const { loadCredentials } = await import("../lib/api");
        const creds = await loadCredentials();
        
        if (creds) {
          // Set the auth method based on saved credentials
          if (creds.auth_method === "token" || creds.auth_method === "key") {
            setAuthMethod(creds.auth_method);
          }
          
          // Populate form fields based on auth method
          if (creds.auth_method === "token" && creds.token) {
            setToken(creds.token);
          } else if (creds.auth_method === "key") {
            if (creds.email) {
              setEmail(creds.email);
            }
            if (creds.api_key) {
              setApiKey(creds.api_key);
            }
          }
          
          // Set remember me to true since credentials were saved
          setRemember(true);
        }
      } catch (error) {
        // Silently fail - no credentials found or error loading
        console.debug("No saved credentials found or error loading:", error);
      } finally {
        setCredentialsLoaded(true);
      }
    };

    loadAndPopulateCredentials();
  }, [credentialsLoaded]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    try {
      await authenticate({
        auth_method: authMethod,
        token: authMethod === "token" ? token : undefined,
        email: authMethod === "key" ? email : undefined,
        api_key: authMethod === "key" ? apiKey : undefined,
        remember,
      });
      navigate("/");
    } catch (error) {
      // Error is handled by store
    }
  };

  return (
    <div className="min-h-screen flex items-center justify-center bg-gradient-to-br from-base-200 via-base-100 to-base-200 p-4 sm:p-6 lg:p-8">
      <div className="card w-full max-w-md bg-base-100 shadow-xl border border-base-300">
        <div className="card-body p-6 sm:p-8 lg:p-10">
          {/* Header Section - Centered and Symmetrical */}
          <div className="text-center mb-6 sm:mb-8">
            <div className="inline-flex items-center justify-center w-16 h-16 sm:w-20 sm:h-20 rounded-full bg-primary/10 mb-4 sm:mb-5">
              <svg
                xmlns="http://www.w3.org/2000/svg"
                className="h-8 w-8 sm:h-10 sm:w-10 text-primary"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
                aria-hidden="true"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth="2"
                  d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z"
                />
              </svg>
            </div>
            <h1 className="text-2xl sm:text-3xl font-bold mb-2 text-base-content">
              Cloudflare Tunnel Manager
            </h1>
            <p className="text-sm sm:text-base text-base-content/70">
              Authenticate with your Cloudflare account to get started.
            </p>
          </div>

          {/* Error Alert - Consistent spacing */}
          {error && (
            <div className="mb-6">
              <ErrorAlert message={error} onDismiss={() => setError(null)} />
            </div>
          )}

          {/* Auth Method Tabs - Balanced and Symmetrical */}
          <div className="tabs tabs-boxed mb-6 sm:mb-8 bg-base-200 w-full">
            <button
              type="button"
              className={`tab flex-1 transition-all duration-200 text-sm sm:text-base ${
                authMethod === "token" 
                  ? "tab-active bg-primary text-primary-content font-semibold" 
                  : "hover:bg-base-300 text-base-content/70"
              }`}
              onClick={() => {
                setAuthMethod("token");
                setError(null);
              }}
              aria-pressed={authMethod === "token"}
              aria-label="Authenticate with API Token"
            >
              API Token
            </button>
            <button
              type="button"
              className={`tab flex-1 transition-all duration-200 text-sm sm:text-base ${
                authMethod === "key" 
                  ? "tab-active bg-primary text-primary-content font-semibold" 
                  : "hover:bg-base-300 text-base-content/70"
              }`}
              onClick={() => {
                setAuthMethod("key");
                setError(null);
              }}
              aria-pressed={authMethod === "key"}
              aria-label="Authenticate with Email and API Key"
            >
              Email + API Key
            </button>
          </div>

          {/* Form Section - Consistent spacing and symmetry */}
          <form onSubmit={handleSubmit} className="space-y-5 sm:space-y-6">
            {authMethod === "token" ? (
              <div className="form-control">
                <label htmlFor="api-token" className="label pb-2">
                  <span className="label-text font-semibold text-sm sm:text-base">API Token</span>
                </label>
                <input
                  id="api-token"
                  type="password"
                  className="input input-bordered w-full focus:input-primary transition-all duration-200 h-11 sm:h-12"
                  value={token}
                  onChange={(e) => setToken(e.target.value)}
                  placeholder="Your Cloudflare API Token"
                  required
                  aria-required="true"
                  aria-describedby="api-token-help"
                />
                <label htmlFor="api-token" className="label pt-2 pb-0">
                  <span id="api-token-help" className="label-text-alt">
                    <a
                      href="https://dash.cloudflare.com/profile/api-tokens"
                      target="_blank"
                      rel="noopener noreferrer"
                      className="link link-primary text-xs hover:underline inline-flex items-center gap-1"
                    >
                      Get your API token
                      <svg
                        xmlns="http://www.w3.org/2000/svg"
                        className="h-3 w-3"
                        fill="none"
                        viewBox="0 0 24 24"
                        stroke="currentColor"
                        aria-hidden="true"
                      >
                        <path
                          strokeLinecap="round"
                          strokeLinejoin="round"
                          strokeWidth="2"
                          d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"
                        />
                      </svg>
                    </a>
                  </span>
                </label>
              </div>
            ) : (
              <div className="space-y-5 sm:space-y-6">
                <div className="form-control">
                  <label htmlFor="email" className="label pb-2">
                    <span className="label-text font-semibold text-sm sm:text-base">Email Address</span>
                  </label>
                  <input
                    id="email"
                    type="email"
                    className="input input-bordered w-full focus:input-primary transition-all duration-200 h-11 sm:h-12"
                    value={email}
                    onChange={(e) => setEmail(e.target.value)}
                    placeholder="your@email.com"
                    required
                    aria-required="true"
                    autoComplete="email"
                  />
                </div>
                <div className="form-control">
                  <label htmlFor="api-key" className="label pb-2">
                    <span className="label-text font-semibold text-sm sm:text-base">Global API Key</span>
                  </label>
                  <input
                    id="api-key"
                    type="password"
                    className="input input-bordered w-full focus:input-primary transition-all duration-200 h-11 sm:h-12"
                    value={apiKey}
                    onChange={(e) => setApiKey(e.target.value)}
                    placeholder="Your Global API Key"
                    required
                    aria-required="true"
                    aria-describedby="api-key-help"
                    autoComplete="off"
                  />
                  <label htmlFor="api-key" className="label pt-2 pb-0">
                    <span id="api-key-help" className="label-text-alt">
                      <a
                        href="https://dash.cloudflare.com/profile/api-tokens"
                        target="_blank"
                        rel="noopener noreferrer"
                        className="link link-primary text-xs hover:underline inline-flex items-center gap-1"
                      >
                        Get your API key
                        <svg
                          xmlns="http://www.w3.org/2000/svg"
                          className="h-3 w-3"
                          fill="none"
                          viewBox="0 0 24 24"
                          stroke="currentColor"
                          aria-hidden="true"
                        >
                          <path
                            strokeLinecap="round"
                            strokeLinejoin="round"
                            strokeWidth="2"
                            d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"
                          />
                        </svg>
                      </a>
                    </span>
                  </label>
                </div>
              </div>
            )}

            {/* Remember Me Checkbox - Consistent spacing */}
            <div className="form-control pt-1">
              <label className="label cursor-pointer justify-start gap-3 py-2 sm:py-3">
                <input
                  type="checkbox"
                  className="checkbox checkbox-primary"
                  checked={remember}
                  onChange={(e) => setRemember(e.target.checked)}
                  aria-label="Remember credentials"
                />
                <span className="label-text text-sm sm:text-base">Remember me</span>
              </label>
            </div>

            {/* Submit Button - Prominent and accessible */}
            <div className="form-control pt-2 sm:pt-3">
              <button
                type="submit"
                className="btn btn-primary btn-lg w-full h-12 sm:h-14 text-base sm:text-lg font-semibold shadow-lg hover:shadow-xl transition-all duration-200"
                disabled={loading}
                aria-busy={loading}
              >
                {loading ? (
                  <>
                    <span className="loading loading-spinner loading-sm"></span>
                    <span>Authenticating...</span>
                  </>
                ) : (
                  "Authenticate"
                )}
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}

