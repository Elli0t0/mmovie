import type { ComponentType } from "react";
import { Link } from "react-router-dom";
import { GridIcon } from "./icons";

/** One empty state everywhere (B6): per-screen icon + title + optional action. */
export default function EmptyState({ title, body, action, icon: Icon = GridIcon }: {
  title: string; body?: string;
  action?: { label: string; to: string };
  icon?: ComponentType<{ className?: string }>;
}) {
  return (
    <div className="px-6 py-16 text-center">
      <div aria-hidden className="mx-auto mb-4 grid size-12 place-items-center rounded-full bg-surface-2 text-muted">
        <Icon className="size-6" />
      </div>
      <p className="t-h1">{title}</p>
      {body && <p className="t-body mx-auto mt-2 max-w-sm text-muted">{body}</p>}
      {action && <Link to={action.to} className="btn-primary mt-5">{action.label}</Link>}
    </div>
  );
}
