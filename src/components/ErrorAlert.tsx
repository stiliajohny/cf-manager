/**
 * Error alert component with enhanced formatting for detailed error messages
 */
interface ErrorAlertProps {
  message: string;
  title?: string;
  onDismiss?: () => void;
}

export function ErrorAlert({ message, title, onDismiss }: ErrorAlertProps) {
  // Split message into lines and format bullet points
  const formatMessage = (msg: string) => {
    const lines = msg.split('\n');
    return lines.map((line, index) => {
      // Check if line starts with bullet point
      if (line.trim().startsWith('•')) {
        return (
          <div key={index} className="ml-4 mb-1">
            <span className="text-error/80">•</span>
            <span className="ml-2">{line.trim().substring(1).trim()}</span>
          </div>
        );
      }
      // Check if line starts with dash (alternative bullet)
      if (line.trim().startsWith('-') && line.trim().length > 1) {
        return (
          <div key={index} className="ml-4 mb-1">
            <span className="text-error/80">-</span>
            <span className="ml-2">{line.trim().substring(1).trim()}</span>
          </div>
        );
      }
      // Regular line
      if (line.trim() === '') {
        return <div key={index} className="mb-1" />;
      }
      return (
        <div key={index} className={index === 0 ? 'font-medium' : ''}>
          {line}
        </div>
      );
    });
  };

  return (
    <div className="alert alert-error shadow-md border border-error/20 mb-4">
      <svg
        xmlns="http://www.w3.org/2000/svg"
        className="stroke-current shrink-0 h-5 w-5 flex-shrink-0"
        fill="none"
        viewBox="0 0 24 24"
      >
        <path
          strokeLinecap="round"
          strokeLinejoin="round"
          strokeWidth="2"
          d="M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z"
        />
      </svg>
      <div className="flex-1 min-w-0">
        {title && <div className="font-semibold text-sm mb-2">{title}</div>}
        <div className="text-sm break-words leading-relaxed">
          {formatMessage(message)}
        </div>
      </div>
      {onDismiss && (
        <button 
          className="btn btn-sm btn-ghost btn-circle hover:bg-error/20 flex-shrink-0"
          onClick={onDismiss}
          aria-label="Dismiss error"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            className="h-4 w-4"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth="2"
              d="M6 18L18 6M6 6l12 12"
            />
          </svg>
        </button>
      )}
    </div>
  );
}

