/**
 * Loading spinner component
 */
export function LoadingSpinner() {
  return (
    <div className="flex flex-col justify-center items-center p-12 gap-4">
      <span className="loading loading-spinner loading-lg text-primary"></span>
      <p className="text-sm text-base-content/60">Loading...</p>
    </div>
  );
}

