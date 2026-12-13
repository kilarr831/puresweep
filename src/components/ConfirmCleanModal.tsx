import React, { useState } from "react";
import { AlertTriangle, Loader2, ShieldCheck, Trash2, X } from "lucide-react";
import { TranslationDict } from "../i18n/translations";
import { formatBytes } from "../types/cleaner";

interface ConfirmCleanModalProps {
  open: boolean;
  targetCount: number;
  estimatedBytes: number;
  cleaning: boolean;
  t: TranslationDict;
  onCancel: () => void;
  onConfirm: (permanent: boolean) => void;
}

export const ConfirmCleanModal: React.FC<ConfirmCleanModalProps> = ({
  open,
  targetCount,
  estimatedBytes,
  cleaning,
  t,
  onCancel,
  onConfirm,
}) => {
  const [permanent, setPermanent] = useState(false);

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/75 backdrop-blur-sm p-4">
      <div className="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between border-b border-slate-800/80 px-6 py-4">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-400">
              <Trash2 className="h-5 w-5" />
            </div>
            <h3 className="text-lg font-semibold text-white">{t.confirmTitle}</h3>
          </div>
          {!cleaning && (
            <button
              onClick={onCancel}
              className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-800 hover:text-slate-200 transition"
            >
              <X className="h-5 w-5" />
            </button>
          )}
        </div>

        <div className="px-6 py-5 space-y-4">
          <div className="flex items-center justify-between rounded-xl bg-slate-950/80 border border-slate-800 px-4 py-3">
            <div>
              <div className="text-xs uppercase tracking-wider text-slate-400">
                {t.estimatedSpace}
              </div>
              <div className="text-2xl font-bold text-emerald-400">
                {formatBytes(estimatedBytes)}
              </div>
            </div>
            <div className="text-right">
              <div className="text-sm font-medium text-slate-200">
                {targetCount} {t.itemsSelected}
              </div>
              <div className="text-xs text-emerald-400/90 flex items-center justify-end gap-1 mt-0.5">
                <ShieldCheck className="h-3.5 w-3.5" />
                {t.shieldActive}
              </div>
            </div>
          </div>

          <p className="text-sm text-slate-300">{t.confirmDesc}</p>

          <div className="space-y-2.5">
            <button
              type="button"
              disabled={cleaning}
              onClick={() => setPermanent(false)}
              className={`w-full text-left rounded-xl border p-3.5 transition ${
                !permanent
                  ? "border-emerald-500/70 bg-emerald-500/10"
                  : "border-slate-800 bg-slate-950/40 hover:border-slate-700"
              }`}
            >
              <div className="flex items-center justify-between">
                <span className="font-medium text-sm text-white flex items-center gap-2">
                  <ShieldCheck className="h-4 w-4 text-emerald-400" />
                  {t.modeTrashTitle}
                </span>
                <span
                  className={`h-4 w-4 rounded-full border flex items-center justify-center ${
                    !permanent ? "border-emerald-400" : "border-slate-600"
                  }`}
                >
                  {!permanent && <span className="h-2 w-2 rounded-full bg-emerald-400" />}
                </span>
              </div>
              <p className="mt-1 text-xs text-slate-400 pl-6">{t.modeTrashDesc}</p>
            </button>

            <button
              type="button"
              disabled={cleaning}
              onClick={() => setPermanent(true)}
              className={`w-full text-left rounded-xl border p-3.5 transition ${
                permanent
                  ? "border-rose-500/70 bg-rose-500/10"
                  : "border-slate-800 bg-slate-950/40 hover:border-slate-700"
              }`}
            >
              <div className="flex items-center justify-between">
                <span className="font-medium text-sm text-white flex items-center gap-2">
                  <AlertTriangle className="h-4 w-4 text-rose-400" />
                  {t.modePermanentTitle}
                </span>
                <span
                  className={`h-4 w-4 rounded-full border flex items-center justify-center ${
                    permanent ? "border-rose-400" : "border-slate-600"
                  }`}
                >
                  {permanent && <span className="h-2 w-2 rounded-full bg-rose-400" />}
                </span>
              </div>
              <p className="mt-1 text-xs text-slate-400 pl-6">{t.modePermanentDesc}</p>
            </button>
          </div>
        </div>

        <div className="flex items-center justify-end gap-3 border-t border-slate-800/80 bg-slate-950/50 px-6 py-3.5">
          <button
            type="button"
            disabled={cleaning}
            onClick={onCancel}
            className="rounded-xl px-4 py-2 text-sm font-medium text-slate-300 hover:bg-slate-800 transition disabled:opacity-50"
          >
            {t.cancelBtn}
          </button>
          <button
            type="button"
            disabled={cleaning}
            onClick={() => onConfirm(permanent)}
            className={`inline-flex items-center gap-2 rounded-xl px-5 py-2 text-sm font-semibold text-white shadow-lg transition disabled:opacity-60 ${
              permanent
                ? "bg-rose-600 hover:bg-rose-500 shadow-rose-600/20"
                : "bg-emerald-600 hover:bg-emerald-500 shadow-emerald-600/20"
            }`}
          >
            {cleaning ? (
              <>
                <Loader2 className="h-4 w-4 animate-spin" />
                {t.cleaningInProgress}
              </>
            ) : permanent ? (
              t.confirmPermBtn
            ) : (
              t.confirmTrashBtn
            )}
          </button>
        </div>
      </div>
    </div>
  );
};
