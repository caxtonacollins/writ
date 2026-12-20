import type { Notice } from "../hooks/useWrit";
import { transactionUrl } from "../lib/config";

export function NoticeBar({ notice, onDismiss }: { notice: Notice; onDismiss: () => void }) {
  return (
    <div className={`notice ${notice.kind}`} role="status">
      <span>
        {notice.kind === "pending" && `${notice.label}: confirm in your wallet, then wait…`}
        {notice.kind === "error" && `${notice.label} failed. ${notice.message}`}
        {notice.kind === "success" && (
          <>
            {notice.label} confirmed.{" "}
            <a href={transactionUrl(notice.hash)} target="_blank" rel="noreferrer">
              <code>{notice.hash}</code>
            </a>
          </>
        )}
      </span>
      {notice.kind !== "pending" && <button onClick={onDismiss}>Dismiss</button>}
    </div>
  );
}
