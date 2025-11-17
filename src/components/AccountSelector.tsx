/**
 * Account selector dropdown component
 */
import { useAuthStore } from "../stores/authStore";

export function AccountSelector() {
  const { accounts, selectedAccount, setSelectedAccount, loading } = useAuthStore();

  if (loading) {
    return (
      <div className="form-control w-full max-w-xs">
        <label className="label">
          <span className="label-text">Account</span>
        </label>
        <div className="select select-bordered w-full flex items-center justify-center h-12">
          <span className="loading loading-spinner loading-sm"></span>
        </div>
      </div>
    );
  }

  if (accounts.length === 0) {
    return null;
  }

  return (
    <div className="form-control w-full sm:w-auto sm:max-w-xs">
      <label className="label pb-2 hidden sm:block">
        <span className="label-text font-medium text-sm">Account</span>
      </label>
      <select
        className="select select-bordered w-full focus:select-primary transition-colors duration-200 text-sm"
        value={selectedAccount?.id || ""}
        onChange={(e) => {
          const account = accounts.find((a) => a.id === e.target.value);
          setSelectedAccount(account || null);
        }}
      >
        {accounts.map((account) => (
          <option key={account.id} value={account.id}>
            {account.name}
          </option>
        ))}
      </select>
    </div>
  );
}

