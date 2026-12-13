import React, { useEffect, useMemo, useState } from "react";
import {
  CheckCircle2,
  CheckSquare,
  Copy,
  ExternalLink,
  File,
  FileArchive,
  FileText,
  FileVideo,
  FolderOpen,
  FolderSearch,
  HardDrive,
  Loader2,
  Lock,
  Package,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Square,
  Trash2,
  Zap,
} from "lucide-react";
import {
  cleanItems,
  getSystemOverview,
  pickFolderDialog,
  revealInFolder,
  scanDuplicates,
  scanJunk,
  scanLargeFiles,
} from "./api/tauri";
import { ConfirmCleanModal } from "./components/ConfirmCleanModal";
import { translations } from "./i18n/translations";
import {
  CleanTarget,
  DuplicateScanReport,
  formatBytes,
  formatDateShort,
  JunkItem,
  JunkScanReport,
  Lang,
  SpaceScanReport,
  SystemOverview,
} from "./types/cleaner";

type NavTab = "overview" | "junk" | "large" | "duplicates";

interface PendingCleanState {
  source: "junk" | "large" | "duplicates";
  targets: CleanTarget[];
  estimatedBytes: number;
}

export const App: React.FC = () => {
  const [lang, setLang] = useState<Lang>(() => {
    const saved = localStorage.getItem("puresweep_lang");
    if (saved === "en" || saved === "ru") return saved;
    return navigator.language.toLowerCase().startsWith("ru") ? "ru" : "en";
  });

  const t = translations[lang];

  const toggleLang = (next: Lang) => {
    setLang(next);
    localStorage.setItem("puresweep_lang", next);
  };

  const [activeTab, setActiveTab] = useState<NavTab>("overview");
  const [overview, setOverview] = useState<SystemOverview | null>(null);
  const [sessionFreed, setSessionFreed] = useState<number>(0);
  const [toast, setToast] = useState<{ title: string; detail: string } | null>(null);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);

  // Junk scan state
  const [junkReport, setJunkReport] = useState<JunkScanReport | null>(null);
  const [scanningJunk, setScanningJunk] = useState<boolean>(false);
  const [selectedJunkIds, setSelectedJunkIds] = useState<Set<string>>(new Set());

  // Large files & space state
  const [spaceRoot, setSpaceRoot] = useState<string>("");
  const [minSizeMb, setMinSizeMb] = useState<number>(50);
  const [kindFilter, setKindFilter] = useState<string>("all");
  const [spaceReport, setSpaceReport] = useState<SpaceScanReport | null>(null);
  const [scanningSpace, setScanningSpace] = useState<boolean>(false);
  const [selectedLargePaths, setSelectedLargePaths] = useState<Set<string>>(new Set());

  // Duplicates state
  const [dupRoot, setDupRoot] = useState<string>("");
  const [minDupKb, setMinDupKb] = useState<number>(100);
  const [dupReport, setDupReport] = useState<DuplicateScanReport | null>(null);
  const [scanningDups, setScanningDups] = useState<boolean>(false);
  const [selectedDupPaths, setSelectedDupPaths] = useState<Set<string>>(new Set());

  // Clean confirmation modal
  const [pendingClean, setPendingClean] = useState<PendingCleanState | null>(null);
  const [cleaning, setCleaning] = useState<boolean>(false);

  const loadOverview = async () => {
    try {
      const data = await getSystemOverview();
      setOverview(data);
      const homeLoc = data.quickLocations.find((q) => q.id === "home");
      const dlLoc = data.quickLocations.find((q) => q.id === "downloads");
      const fallbackDrive = data.disks[0]?.mountPoint ?? "";

      setSpaceRoot((prev) => prev || homeLoc?.path || fallbackDrive);
      setDupRoot((prev) => prev || dlLoc?.path || homeLoc?.path || fallbackDrive);
    } catch (err) {
      setErrorBanner(String(err));
    }
  };

  useEffect(() => {
    void loadOverview();
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => setToast(null), 6500);
    return () => window.clearTimeout(timer);
  }, [toast]);

  const handleRunJunkScan = async () => {
    setErrorBanner(null);
    setScanningJunk(true);
    try {
      const report = await scanJunk();
      setJunkReport(report);
      const rec = new Set<string>();
      for (const item of report.items) {
        if (item.recommended) rec.add(item.id);
      }
      setSelectedJunkIds(rec);
    } catch (err) {
      setErrorBanner(String(err));
    } finally {
      setScanningJunk(false);
    }
  };

  const handleRunSpaceScan = async (overridePath?: string) => {
    const targetPath = overridePath ?? spaceRoot;
    if (!targetPath) return;
    setErrorBanner(null);
    setScanningSpace(true);
    try {
      const report = await scanLargeFiles(targetPath, minSizeMb);
      setSpaceReport(report);
      setSelectedLargePaths(new Set());
    } catch (err) {
      setErrorBanner(String(err));
    } finally {
      setScanningSpace(false);
    }
  };

  const handleRunDupScan = async (overridePath?: string) => {
    const targetPath = overridePath ?? dupRoot;
    if (!targetPath) return;
    setErrorBanner(null);
    setScanningDups(true);
    try {
      const report = await scanDuplicates(targetPath, minDupKb);
      setDupReport(report);
      const autoCopies = new Set<string>();
      for (const grp of report.groups) {
        for (const f of grp.files) {
          if (!f.keepOriginal) autoCopies.add(f.path);
        }
      }
      setSelectedDupPaths(autoCopies);
    } catch (err) {
      setErrorBanner(String(err));
    } finally {
      setScanningDups(false);
    }
  };

  const selectedJunkSummary = useMemo(() => {
    if (!junkReport) return { bytes: 0, targets: [] as CleanTarget[] };
    let bytes = 0;
    const targets: CleanTarget[] = [];
    for (const item of junkReport.items) {
      if (selectedJunkIds.has(item.id)) {
        bytes += item.sizeBytes;
        for (const tp of item.targetPaths) {
          targets.push({ path: tp, contentsOnly: item.contentsOnly });
        }
      }
    }
    return { bytes, targets };
  }, [junkReport, selectedJunkIds]);

  const filteredLargeFiles = useMemo(() => {
    if (!spaceReport) return [];
    if (kindFilter === "all") return spaceReport.largeFiles;
    return spaceReport.largeFiles.filter((f) => f.kind === kindFilter);
  }, [spaceReport, kindFilter]);

  const selectedLargeSummary = useMemo(() => {
    if (!spaceReport) return { bytes: 0, targets: [] as CleanTarget[] };
    let bytes = 0;
    const targets: CleanTarget[] = [];
    for (const f of spaceReport.largeFiles) {
      if (selectedLargePaths.has(f.path)) {
        bytes += f.sizeBytes;
        targets.push({ path: f.path, contentsOnly: false });
      }
    }
    return { bytes, targets };
  }, [spaceReport, selectedLargePaths]);

  const selectedDupSummary = useMemo(() => {
    if (!dupReport) return { bytes: 0, targets: [] as CleanTarget[] };
    let bytes = 0;
    const targets: CleanTarget[] = [];
    for (const grp of dupReport.groups) {
      for (const f of grp.files) {
        if (selectedDupPaths.has(f.path)) {
          bytes += grp.sizeBytes;
          targets.push({ path: f.path, contentsOnly: false });
        }
      }
    }
    return { bytes, targets };
  }, [dupReport, selectedDupPaths]);

  const handleConfirmClean = async (permanent: boolean) => {
    if (!pendingClean) return;
    setCleaning(true);
    setErrorBanner(null);
    try {
      const report = await cleanItems(pendingClean.targets, permanent);
      setSessionFreed((prev) => prev + report.freedBytes);

      const actionText = permanent
        ? `${report.cleanedCount} ${t.deletedPermMsg}`
        : `${report.cleanedCount} ${t.movedToTrashMsg}`;
      const skipText =
        report.skippedLockedCount > 0
          ? ` • ${report.skippedLockedCount} ${t.skippedLockedMsg}`
          : "";

      setToast({
        title: `${t.cleanedSuccess} ${formatBytes(report.freedBytes)}`,
        detail: `${actionText}${skipText}`,
      });

      const source = pendingClean.source;
      const cleanedSet = new Set(pendingClean.targets.map((tg) => tg.path));
      setPendingClean(null);

      void loadOverview();

      if (source === "junk") {
        await handleRunJunkScan();
      } else if (source === "large" && spaceReport) {
        setSpaceReport({
          ...spaceReport,
          largeFiles: spaceReport.largeFiles.filter((f) => !cleanedSet.has(f.path)),
        });
        setSelectedLargePaths(new Set());
      } else if (source === "duplicates" && dupReport) {
        const updatedGroups = dupReport.groups
          .map((g) => {
            const remaining = g.files.filter((f) => !cleanedSet.has(f.path));
            return {
              ...g,
              files: remaining,
              reclaimableBytes:
                remaining.length > 1 ? g.sizeBytes * (remaining.length - 1) : 0,
            };
          })
          .filter((g) => g.files.length >= 2);

        setDupReport({
          ...dupReport,
          groups: updatedGroups,
          totalReclaimableBytes: updatedGroups.reduce(
            (acc, g) => acc + g.reclaimableBytes,
            0
          ),
          totalDuplicateFiles: updatedGroups.reduce(
            (acc, g) => acc + (g.files.length - 1),
            0
          ),
        });
        setSelectedDupPaths(new Set());
      }
    } catch (err) {
      setErrorBanner(String(err));
      setPendingClean(null);
    } finally {
      setCleaning(false);
    }
  };

  const categoryLabel = (cat: string): string => {
    const map: Record<string, string> = {
      system_temp: t.cat_system_temp,
      browsers: t.cat_browsers,
      messengers: t.cat_messengers,
      installers: t.cat_installers,
      dev_gaming: t.cat_dev_gaming,
    };
    return map[cat] ?? cat;
  };

  const renderFileKindIcon = (kind: string) => {
    switch (kind) {
      case "video":
        return <FileVideo className="h-4 w-4 text-purple-400 shrink-0" />;
      case "archive":
        return <FileArchive className="h-4 w-4 text-amber-400 shrink-0" />;
      case "installer":
        return <Package className="h-4 w-4 text-cyan-400 shrink-0" />;
      case "document":
        return <FileText className="h-4 w-4 text-blue-400 shrink-0" />;
      default:
        return <File className="h-4 w-4 text-slate-400 shrink-0" />;
    }
  };

  const toggleJunkItem = (item: JunkItem) => {
    setSelectedJunkIds((prev) => {
      const next = new Set(prev);
      if (next.has(item.id)) next.delete(item.id);
      else next.add(item.id);
      return next;
    });
  };

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-slate-950 text-slate-100">
      {/* Ambient background glow */}
      <div className="pointer-events-none fixed -top-40 -left-40 h-96 w-96 rounded-full bg-emerald-500/10 blur-3xl" />
      <div className="pointer-events-none fixed -bottom-40 -right-40 h-96 w-96 rounded-full bg-cyan-500/10 blur-3xl" />

      {/* Sidebar */}
      <aside className="relative z-10 flex w-72 shrink-0 flex-col justify-between border-r border-slate-800/80 bg-slate-900/65 backdrop-blur-xl p-4">
        <div className="space-y-6">
          {/* Brand */}
          <div className="flex items-center gap-3 px-2 pt-1">
            <img
              src="/logo.svg"
              alt="PureSweep"
              className="h-10 w-10 rounded-xl shadow-lg shadow-emerald-500/20"
            />
            <div>
              <div className="flex items-center gap-2">
                <span className="text-lg font-bold tracking-tight text-white">
                  PureSweep
                </span>
                <span className="rounded-md bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-emerald-400">
                  v0.1
                </span>
              </div>
              <p className="text-[11px] text-slate-400">{t.appSubtitle}</p>
            </div>
          </div>

          {/* Navigation */}
          <nav className="space-y-1.5">
            {(
              [
                { id: "overview", label: t.navOverview, icon: Sparkles },
                {
                  id: "junk",
                  label: t.navJunk,
                  icon: Trash2,
                  badge: junkReport ? formatBytes(junkReport.recommendedBytes) : undefined,
                },
                { id: "large", label: t.navLarge, icon: FolderSearch },
                {
                  id: "duplicates",
                  label: t.navDuplicates,
                  icon: Copy,
                  badge:
                    dupReport && dupReport.totalReclaimableBytes > 0
                      ? formatBytes(dupReport.totalReclaimableBytes)
                      : undefined,
                },
              ] as const
            ).map((item) => {
              const Icon = item.icon;
              const active = activeTab === item.id;
              return (
                <button
                  key={item.id}
                  onClick={() => setActiveTab(item.id)}
                  className={`flex w-full items-center justify-between rounded-xl px-3.5 py-2.5 text-sm font-medium transition ${
                    active
                      ? "bg-gradient-to-r from-emerald-500/20 to-cyan-500/10 text-white border border-emerald-500/30 shadow-sm"
                      : "text-slate-400 hover:bg-slate-800/60 hover:text-slate-200 border border-transparent"
                  }`}
                >
                  <span className="flex items-center gap-3">
                    <Icon
                      className={`h-4 w-4 ${
                        active ? "text-emerald-400" : "text-slate-400"
                      }`}
                    />
                    {item.label}
                  </span>
                  {"badge" in item && item.badge && (
                    <span className="rounded-full bg-slate-800 px-2 py-0.5 text-[11px] font-semibold text-emerald-400">
                      {item.badge}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>
        </div>

        {/* Bottom Status & Language Toggle */}
        <div className="space-y-3">
          {sessionFreed > 0 && (
            <div className="rounded-xl border border-emerald-500/25 bg-emerald-500/10 px-3.5 py-2.5">
              <div className="text-[11px] text-emerald-300/80">{t.sessionFreed}</div>
              <div className="text-base font-bold text-emerald-400">
                +{formatBytes(sessionFreed)}
              </div>
            </div>
          )}

          <div className="rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2.5 flex items-center gap-2.5">
            <ShieldCheck className="h-5 w-5 text-emerald-400 shrink-0" />
            <div>
              <div className="text-xs font-semibold text-slate-200">
                {t.shieldActive}
              </div>
              <div className="text-[11px] text-slate-400">{t.shieldSub}</div>
            </div>
          </div>

          <div className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/70 p-1">
            <button
              onClick={() => toggleLang("en")}
              className={`flex-1 rounded-lg py-1.5 text-xs font-semibold transition ${
                lang === "en"
                  ? "bg-slate-800 text-white shadow"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              EN • English
            </button>
            <button
              onClick={() => toggleLang("ru")}
              className={`flex-1 rounded-lg py-1.5 text-xs font-semibold transition ${
                lang === "ru"
                  ? "bg-slate-800 text-white shadow"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              RU • Русский
            </button>
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <main className="relative z-10 flex-1 overflow-y-auto p-7">
        {/* Toast notification */}
        {toast && (
          <div className="mb-5 flex items-center justify-between rounded-2xl border border-emerald-500/40 bg-emerald-500/15 px-5 py-3.5 backdrop-blur-md">
            <div className="flex items-center gap-3">
              <CheckCircle2 className="h-5 w-5 text-emerald-400 shrink-0" />
              <div>
                <div className="text-sm font-semibold text-white">{toast.title}</div>
                <div className="text-xs text-emerald-200/80">{toast.detail}</div>
              </div>
            </div>
            <button
              onClick={() => setToast(null)}
              className="text-xs text-emerald-300 hover:text-white"
            >
              ✕
            </button>
          </div>
        )}

        {errorBanner && (
          <div className="mb-5 rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-xs text-rose-200">
            {errorBanner}
          </div>
        )}

        {/* TAB 1: SMART CARE OVERVIEW */}
        {activeTab === "overview" && (
          <div className="space-y-7 max-w-5xl mx-auto">
            {/* Hero Smart Scan Card */}
            <div className="relative overflow-hidden rounded-3xl border border-slate-800 bg-gradient-to-br from-slate-900 via-slate-900/95 to-emerald-950/30 p-7 shadow-xl">
              <div className="flex flex-col md:flex-row md:items-center justify-between gap-6">
                <div className="space-y-3 max-w-xl">
                  <div className="inline-flex items-center gap-2 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-3 py-1 text-xs font-medium text-emerald-300">
                    <Zap className="h-3.5 w-3.5" />
                    {overview ? `${overview.hostName} • ${overview.osName}` : "Rust Multi-Core Engine"}
                  </div>
                  <h1 className="text-2xl md:text-3xl font-bold tracking-tight text-white">
                    {t.heroTitle}
                  </h1>
                  <p className="text-sm text-slate-300 leading-relaxed">{t.heroDesc}</p>

                  <div className="pt-2 flex flex-wrap items-center gap-3">
                    <button
                      disabled={scanningJunk}
                      onClick={handleRunJunkScan}
                      className="inline-flex items-center gap-2.5 rounded-2xl bg-gradient-to-r from-emerald-500 to-cyan-500 px-6 py-3 text-sm font-semibold text-slate-950 shadow-lg shadow-emerald-500/25 hover:brightness-110 transition disabled:opacity-60"
                    >
                      {scanningJunk ? (
                        <>
                          <Loader2 className="h-4 w-4 animate-spin" />
                          {t.scanningNow}
                        </>
                      ) : (
                        <>
                          <Sparkles className="h-4 w-4" />
                          {junkReport ? t.rescan : t.startSmartScan}
                        </>
                      )}
                    </button>

                    {junkReport && junkReport.items.length > 0 && (
                      <>
                        <button
                          onClick={() => setActiveTab("junk")}
                          className="rounded-2xl border border-slate-700 bg-slate-800/70 px-5 py-3 text-sm font-medium text-slate-200 hover:bg-slate-800 transition"
                        >
                          {t.reviewDetails} ({junkReport.items.length})
                        </button>
                        {selectedJunkSummary.bytes > 0 && (
                          <button
                            onClick={() =>
                              setPendingClean({
                                source: "junk",
                                targets: selectedJunkSummary.targets,
                                estimatedBytes: selectedJunkSummary.bytes,
                              })
                            }
                            className="rounded-2xl border border-emerald-500/40 bg-emerald-500/15 px-5 py-3 text-sm font-semibold text-emerald-300 hover:bg-emerald-500/25 transition"
                          >
                            {t.cleanRecommendedNow} • {formatBytes(selectedJunkSummary.bytes)}
                          </button>
                        )}
                      </>
                    )}
                  </div>
                </div>

                {/* Right Gauge Summary */}
                <div className="flex flex-col items-center justify-center rounded-2xl border border-slate-800/90 bg-slate-950/60 px-7 py-6 min-w-[230px] text-center">
                  {!junkReport ? (
                    <p className="text-xs text-slate-400 max-w-[180px]">{t.noJunkYet}</p>
                  ) : junkReport.totalBytes === 0 ? (
                    <div className="space-y-1">
                      <CheckCircle2 className="h-10 w-10 text-emerald-400 mx-auto" />
                      <div className="text-base font-bold text-white">{t.allCleanTitle}</div>
                      <div className="text-xs text-slate-400">{t.allCleanDesc}</div>
                    </div>
                  ) : (
                    <div className="space-y-1.5">
                      <div className="text-xs uppercase tracking-wider text-slate-400">
                        {t.safeToFree}
                      </div>
                      <div className="text-3xl font-extrabold text-transparent bg-clip-text bg-gradient-to-r from-emerald-400 to-cyan-400">
                        {formatBytes(junkReport.recommendedBytes)}
                      </div>
                      <div className="text-xs text-slate-400">
                        {t.totalFoundLabel}:{" "}
                        <span className="text-slate-200 font-medium">
                          {formatBytes(junkReport.totalBytes)}
                        </span>
                      </div>
                      <div className="pt-1 text-[11px] text-emerald-400/80">
                        {t.scannedIn} {junkReport.scanDurationMs} {t.ms}
                      </div>
                    </div>
                  )}
                </div>
              </div>
            </div>

            {/* Mounted Drives Grid */}
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <h2 className="text-base font-semibold text-slate-200 flex items-center gap-2">
                  <HardDrive className="h-4 w-4 text-cyan-400" />
                  {t.drivesTitle}
                </h2>
                <button
                  onClick={loadOverview}
                  className="inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs text-slate-400 hover:bg-slate-800 hover:text-slate-200 transition"
                >
                  <RefreshCw className="h-3.5 w-3.5" />
                  {t.rescan}
                </button>
              </div>

              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {overview?.disks.map((disk) => {
                  const highUsage = disk.usagePercent >= 85;
                  return (
                    <div
                      key={disk.mountPoint}
                      className="rounded-2xl border border-slate-800/90 bg-slate-900/60 p-5 space-y-3 hover:border-slate-700 transition"
                    >
                      <div className="flex items-center justify-between">
                        <div className="flex items-center gap-3">
                          <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-slate-800 text-cyan-400">
                            <HardDrive className="h-5 w-5" />
                          </div>
                          <div>
                            <div className="font-semibold text-white text-sm">
                              {disk.name}{" "}
                              <span className="text-slate-400 font-normal">
                                ({disk.mountPoint})
                              </span>
                            </div>
                            <div className="text-xs text-slate-400">
                              {disk.kind} • {disk.fileSystem || "FS"}
                            </div>
                          </div>
                        </div>
                        <span
                          className={`rounded-lg px-2.5 py-1 text-xs font-bold ${
                            highUsage
                              ? "bg-rose-500/15 text-rose-400"
                              : "bg-emerald-500/15 text-emerald-400"
                          }`}
                        >
                          {disk.usagePercent}% {t.used}
                        </span>
                      </div>

                      <div className="h-2.5 w-full overflow-hidden rounded-full bg-slate-800">
                        <div
                          className={`h-full rounded-full transition-all ${
                            highUsage
                              ? "bg-gradient-to-r from-amber-500 to-rose-500"
                              : "bg-gradient-to-r from-emerald-500 to-cyan-500"
                          }`}
                          style={{ width: `${Math.min(disk.usagePercent, 100)}%` }}
                        />
                      </div>

                      <div className="flex items-center justify-between text-xs text-slate-400">
                        <span>
                          <strong className="text-slate-200">
                            {formatBytes(disk.availableBytes)}
                          </strong>{" "}
                          {t.freeOf} {formatBytes(disk.totalBytes)}
                        </span>
                        <button
                          onClick={() => {
                            setSpaceRoot(disk.mountPoint);
                            setActiveTab("large");
                            void handleRunSpaceScan(disk.mountPoint);
                          }}
                          className="text-cyan-400 hover:text-cyan-300 font-medium"
                        >
                          {t.scanFolderBtn} →
                        </button>
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
          </div>
        )}

        {/* TAB 2: SYSTEM JUNK & APP CACHES */}
        {activeTab === "junk" && (
          <div className="space-y-6 max-w-5xl mx-auto">
            <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div>
                <h1 className="text-2xl font-bold text-white">{t.junkHeader}</h1>
                <p className="text-sm text-slate-400 mt-0.5">{t.junkSub}</p>
              </div>
              <div className="flex items-center gap-2.5">
                <button
                  disabled={scanningJunk}
                  onClick={handleRunJunkScan}
                  className="inline-flex items-center gap-2 rounded-xl border border-slate-700 bg-slate-800 px-4 py-2.5 text-xs font-semibold text-white hover:bg-slate-700 transition disabled:opacity-50"
                >
                  {scanningJunk ? (
                    <Loader2 className="h-4 w-4 animate-spin" />
                  ) : (
                    <RefreshCw className="h-4 w-4" />
                  )}
                  {junkReport ? t.rescan : t.startSmartScan}
                </button>

                {selectedJunkSummary.bytes > 0 && (
                  <button
                    onClick={() =>
                      setPendingClean({
                        source: "junk",
                        targets: selectedJunkSummary.targets,
                        estimatedBytes: selectedJunkSummary.bytes,
                      })
                    }
                    className="inline-flex items-center gap-2 rounded-xl bg-emerald-600 hover:bg-emerald-500 px-5 py-2.5 text-xs font-semibold text-white shadow-lg shadow-emerald-600/20 transition"
                  >
                    <Trash2 className="h-4 w-4" />
                    {t.cleanSelectedBtn} ({formatBytes(selectedJunkSummary.bytes)})
                  </button>
                )}
              </div>
            </div>

            {!junkReport ? (
              <div className="rounded-2xl border border-slate-800 bg-slate-900/50 p-12 text-center space-y-4">
                <Sparkles className="h-10 w-10 text-emerald-400 mx-auto" />
                <p className="text-sm text-slate-300">{t.noJunkYet}</p>
                <button
                  disabled={scanningJunk}
                  onClick={handleRunJunkScan}
                  className="inline-flex items-center gap-2 rounded-xl bg-emerald-600 hover:bg-emerald-500 px-5 py-2.5 text-sm font-semibold text-white transition"
                >
                  {scanningJunk ? (
                    <Loader2 className="h-4 w-4 animate-spin" />
                  ) : (
                    <Sparkles className="h-4 w-4" />
                  )}
                  {t.startSmartScan}
                </button>
              </div>
            ) : junkReport.items.length === 0 ? (
              <div className="rounded-2xl border border-slate-800 bg-slate-900/50 p-12 text-center space-y-2">
                <CheckCircle2 className="h-10 w-10 text-emerald-400 mx-auto" />
                <div className="text-lg font-bold text-white">{t.allCleanTitle}</div>
                <p className="text-sm text-slate-400">{t.allCleanDesc}</p>
              </div>
            ) : (
              <>
                {/* Selection Toolbar */}
                <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-800 bg-slate-900/70 px-4 py-2.5 text-xs">
                  <div className="flex items-center gap-2">
                    <button
                      onClick={() =>
                        setSelectedJunkIds(
                          new Set(
                            junkReport.items
                              .filter((i) => i.recommended)
                              .map((i) => i.id)
                          )
                        )
                      }
                      className="rounded-lg bg-slate-800 px-3 py-1.5 text-slate-200 hover:bg-slate-700 transition"
                    >
                      {t.selectRecommended}
                    </button>
                    <button
                      onClick={() =>
                        setSelectedJunkIds(new Set(junkReport.items.map((i) => i.id)))
                      }
                      className="rounded-lg bg-slate-800 px-3 py-1.5 text-slate-200 hover:bg-slate-700 transition"
                    >
                      {t.selectAll}
                    </button>
                    <button
                      onClick={() => setSelectedJunkIds(new Set())}
                      className="rounded-lg px-3 py-1.5 text-slate-400 hover:bg-slate-800 hover:text-slate-200 transition"
                    >
                      {t.deselectAll}
                    </button>
                  </div>
                  <div className="text-slate-300">
                    {t.selectedToClean}:{" "}
                    <strong className="text-emerald-400 text-sm">
                      {formatBytes(selectedJunkSummary.bytes)}
                    </strong>
                  </div>
                </div>

                {/* Junk Cards */}
                <div className="space-y-3">
                  {junkReport.items.map((item) => {
                    const checked = selectedJunkIds.has(item.id);
                    const title = lang === "ru" ? item.titleRu : item.titleEn;
                    const desc = lang === "ru" ? item.descriptionRu : item.descriptionEn;
                    const safety = lang === "ru" ? item.safetyNoteRu : item.safetyNoteEn;
                    return (
                      <div
                        key={item.id}
                        onClick={() => toggleJunkItem(item)}
                        className={`cursor-pointer rounded-2xl border p-4 transition ${
                          checked
                            ? "border-emerald-500/40 bg-slate-900/90"
                            : "border-slate-800/80 bg-slate-900/45 hover:border-slate-700"
                        }`}
                      >
                        <div className="flex items-start justify-between gap-4">
                          <div className="flex items-start gap-3.5 min-w-0">
                            <div className="pt-0.5 text-emerald-400">
                              {checked ? (
                                <CheckSquare className="h-5 w-5" />
                              ) : (
                                <Square className="h-5 w-5 text-slate-500" />
                              )}
                            </div>
                            <div className="space-y-1 min-w-0">
                              <div className="flex flex-wrap items-center gap-2">
                                <span className="font-semibold text-white text-sm">
                                  {title}
                                </span>
                                <span className="rounded-md bg-slate-800 px-2 py-0.5 text-[11px] text-slate-300">
                                  {categoryLabel(item.category)}
                                </span>
                                <span
                                  className={`rounded-md px-2 py-0.5 text-[11px] font-medium ${
                                    item.recommended
                                      ? "bg-emerald-500/15 text-emerald-400"
                                      : "bg-amber-500/15 text-amber-300"
                                  }`}
                                >
                                  {item.recommended ? t.safeBadge : t.optionalBadge}
                                </span>
                              </div>
                              <p className="text-xs text-slate-300">{desc}</p>
                              <p className="text-[11px] text-emerald-400/90 flex items-center gap-1">
                                <ShieldCheck className="h-3.5 w-3.5 shrink-0" />
                                {safety}
                              </p>
                              <div className="text-[11px] text-slate-500 truncate">
                                {item.path}
                              </div>
                            </div>
                          </div>

                          <div className="flex flex-col items-end gap-2 shrink-0">
                            <div className="text-base font-bold text-white">
                              {formatBytes(item.sizeBytes)}
                            </div>
                            <div className="text-[11px] text-slate-400">
                              {item.fileCount.toLocaleString()} {t.filesCount}
                            </div>
                            <button
                              type="button"
                              onClick={(e) => {
                                e.stopPropagation();
                                void revealInFolder(item.path);
                              }}
                              className="inline-flex items-center gap-1 rounded-lg bg-slate-800/80 px-2.5 py-1 text-[11px] text-slate-300 hover:bg-slate-700 hover:text-white transition"
                            >
                              <ExternalLink className="h-3 w-3" />
                              {t.revealInFolder}
                            </button>
                          </div>
                        </div>
                      </div>
                    );
                  })}
                </div>
              </>
            )}
          </div>
        )}

        {/* TAB 3: SPACE LENS & LARGE FILES */}
        {activeTab === "large" && (
          <div className="space-y-6 max-w-5xl mx-auto">
            <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div>
                <h1 className="text-2xl font-bold text-white">{t.largeHeader}</h1>
                <p className="text-sm text-slate-400 mt-0.5">{t.largeSub}</p>
              </div>
              {selectedLargeSummary.bytes > 0 && (
                <button
                  onClick={() =>
                    setPendingClean({
                      source: "large",
                      targets: selectedLargeSummary.targets,
                      estimatedBytes: selectedLargeSummary.bytes,
                    })
                  }
                  className="inline-flex items-center gap-2 rounded-xl bg-emerald-600 hover:bg-emerald-500 px-5 py-2.5 text-xs font-semibold text-white shadow-lg shadow-emerald-600/20 transition"
                >
                  <Trash2 className="h-4 w-4" />
                  {t.cleanSelectedBtn} ({formatBytes(selectedLargeSummary.bytes)})
                </button>
              )}
            </div>

            {/* Folder Controls */}
            <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4 space-y-3">
              <div className="flex flex-wrap items-center gap-2">
                {overview?.quickLocations.map((loc) => (
                  <button
                    key={loc.id}
                    onClick={() => {
                      setSpaceRoot(loc.path);
                      void handleRunSpaceScan(loc.path);
                    }}
                    className={`rounded-lg px-3 py-1.5 text-xs font-medium transition ${
                      spaceRoot === loc.path
                        ? "bg-cyan-500/20 text-cyan-300 border border-cyan-500/40"
                        : "bg-slate-800 text-slate-300 hover:bg-slate-700"
                    }`}
                  >
                    {lang === "ru" ? loc.labelRu : loc.labelEn}
                  </button>
                ))}
                {overview?.disks.map((d) => (
                  <button
                    key={d.mountPoint}
                    onClick={() => {
                      setSpaceRoot(d.mountPoint);
                      void handleRunSpaceScan(d.mountPoint);
                    }}
                    className={`rounded-lg px-3 py-1.5 text-xs font-medium transition ${
                      spaceRoot === d.mountPoint
                        ? "bg-cyan-500/20 text-cyan-300 border border-cyan-500/40"
                        : "bg-slate-800 text-slate-300 hover:bg-slate-700"
                    }`}
                  >
                    {d.mountPoint}
                  </button>
                ))}
              </div>

              <div className="flex flex-wrap items-center gap-3">
                <div className="flex-1 min-w-[220px] rounded-xl border border-slate-800 bg-slate-950 px-3.5 py-2 text-xs text-slate-300 truncate">
                  {spaceRoot || "—"}
                </div>
                <button
                  onClick={async () => {
                    const picked = await pickFolderDialog(t.chooseFolder);
                    if (picked) {
                      setSpaceRoot(picked);
                      void handleRunSpaceScan(picked);
                    }
                  }}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-medium text-slate-200 hover:bg-slate-700 transition"
                >
                  <FolderOpen className="h-3.5 w-3.5" />
                  {t.chooseFolder}
                </button>

                <select
                  value={minSizeMb}
                  onChange={(e) => setMinSizeMb(Number(e.target.value))}
                  className="rounded-xl border border-slate-700 bg-slate-800 px-3 py-2 text-xs text-slate-200"
                >
                  <option value={10}>{t.minSize}: 10 MB</option>
                  <option value={25}>{t.minSize}: 25 MB</option>
                  <option value={50}>{t.minSize}: 50 MB</option>
                  <option value={100}>{t.minSize}: 100 MB</option>
                  <option value={500}>{t.minSize}: 500 MB</option>
                </select>

                <button
                  disabled={scanningSpace || !spaceRoot}
                  onClick={() => handleRunSpaceScan()}
                  className="inline-flex items-center gap-2 rounded-xl bg-cyan-500 hover:bg-cyan-400 px-4 py-2 text-xs font-semibold text-slate-950 transition disabled:opacity-50"
                >
                  {scanningSpace ? (
                    <Loader2 className="h-4 w-4 animate-spin" />
                  ) : (
                    <FolderSearch className="h-4 w-4" />
                  )}
                  {t.scanFolderBtn}
                </button>
              </div>
            </div>

            {spaceReport && (
              <div className="space-y-6">
                <div className="text-xs text-slate-400">
                  {t.scannedSummary}:{" "}
                  <strong className="text-slate-200">
                    {spaceReport.totalScannedFiles.toLocaleString()} {t.filesCount} (
                    {formatBytes(spaceReport.totalScannedBytes)})
                  </strong>{" "}
                  • {t.scannedIn} {spaceReport.scanDurationMs} {t.ms}
                </div>

                {/* Heaviest Subfolders */}
                {spaceReport.topFolders.length > 0 && (
                  <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 space-y-3">
                    <h2 className="text-sm font-semibold text-white">
                      {t.heaviestFolders}
                    </h2>
                    <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                      {spaceReport.topFolders.slice(0, 8).map((folder) => (
                        <div
                          key={folder.path}
                          className="rounded-xl border border-slate-800/90 bg-slate-950/60 p-3 space-y-1.5"
                        >
                          <div className="flex items-center justify-between gap-2 text-xs">
                            <button
                              onClick={() => {
                                setSpaceRoot(folder.path);
                                void handleRunSpaceScan(folder.path);
                              }}
                              className="font-semibold text-slate-200 hover:text-cyan-400 truncate text-left"
                            >
                              📁 {folder.name}
                            </button>
                            <span className="font-bold text-white shrink-0">
                              {formatBytes(folder.sizeBytes)}
                            </span>
                          </div>
                          <div className="h-1.5 w-full rounded-full bg-slate-800 overflow-hidden">
                            <div
                              className="h-full rounded-full bg-gradient-to-r from-cyan-500 to-blue-500"
                              style={{ width: `${Math.min(folder.sharePercent, 100)}%` }}
                            />
                          </div>
                          <div className="flex items-center justify-between text-[11px] text-slate-500">
                            <span>
                              {folder.fileCount.toLocaleString()} {t.filesCount} (
                              {folder.sharePercent}%)
                            </span>
                            <button
                              onClick={() => void revealInFolder(folder.path)}
                              className="text-slate-400 hover:text-white"
                            >
                              {t.revealInFolder}
                            </button>
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}

                {/* Largest Files List */}
                <div className="space-y-3">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <h2 className="text-sm font-semibold text-white">
                      {t.largestFiles} ({filteredLargeFiles.length})
                    </h2>
                    <div className="flex flex-wrap items-center gap-1.5">
                      {[
                        { id: "all", label: t.filterAll },
                        { id: "video", label: t.filterVideo },
                        { id: "installer", label: t.filterInstaller },
                        { id: "archive", label: t.filterArchive },
                        { id: "document", label: t.filterDocument },
                        { id: "other", label: t.filterOther },
                      ].map((f) => (
                        <button
                          key={f.id}
                          onClick={() => setKindFilter(f.id)}
                          className={`rounded-lg px-2.5 py-1 text-xs transition ${
                            kindFilter === f.id
                              ? "bg-slate-800 text-white font-semibold"
                              : "text-slate-400 hover:text-slate-200"
                          }`}
                        >
                          {f.label}
                        </button>
                      ))}
                    </div>
                  </div>

                  {filteredLargeFiles.length === 0 ? (
                    <div className="rounded-xl border border-slate-800 bg-slate-900/40 p-8 text-center text-xs text-slate-400">
                      {t.noLargeFiles}
                    </div>
                  ) : (
                    <div className="space-y-2">
                      {filteredLargeFiles.map((file) => {
                        const checked = selectedLargePaths.has(file.path);
                        return (
                          <div
                            key={file.path}
                            onClick={() =>
                              setSelectedLargePaths((prev) => {
                                const next = new Set(prev);
                                if (next.has(file.path)) next.delete(file.path);
                                else next.add(file.path);
                                return next;
                              })
                            }
                            className={`cursor-pointer flex items-center justify-between gap-4 rounded-xl border px-4 py-3 transition ${
                              checked
                                ? "border-emerald-500/40 bg-slate-900"
                                : "border-slate-800/80 bg-slate-900/45 hover:border-slate-700"
                            }`}
                          >
                            <div className="flex items-center gap-3 min-w-0">
                              {checked ? (
                                <CheckSquare className="h-4 w-4 text-emerald-400 shrink-0" />
                              ) : (
                                <Square className="h-4 w-4 text-slate-500 shrink-0" />
                              )}
                              {renderFileKindIcon(file.kind)}
                              <div className="min-w-0">
                                <div className="text-xs font-semibold text-white truncate">
                                  {file.name}
                                </div>
                                <div className="text-[11px] text-slate-500 truncate">
                                  {file.parentDir} • {formatDateShort(file.modifiedUnix, lang)}
                                </div>
                              </div>
                            </div>

                            <div className="flex items-center gap-3 shrink-0">
                              <span className="text-xs font-bold text-slate-100">
                                {formatBytes(file.sizeBytes)}
                              </span>
                              <button
                                type="button"
                                onClick={(e) => {
                                  e.stopPropagation();
                                  void revealInFolder(file.path);
                                }}
                                className="rounded-lg bg-slate-800 p-1.5 text-slate-300 hover:bg-slate-700 hover:text-white transition"
                                title={t.revealInFolder}
                              >
                                <ExternalLink className="h-3.5 w-3.5" />
                              </button>
                            </div>
                          </div>
                        );
                      })}
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>
        )}

        {/* TAB 4: DUPLICATE FINDER */}
        {activeTab === "duplicates" && (
          <div className="space-y-6 max-w-5xl mx-auto">
            <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div>
                <h1 className="text-2xl font-bold text-white">{t.dupHeader}</h1>
                <p className="text-sm text-slate-400 mt-0.5">{t.dupSub}</p>
              </div>
              {selectedDupSummary.bytes > 0 && (
                <button
                  onClick={() =>
                    setPendingClean({
                      source: "duplicates",
                      targets: selectedDupSummary.targets,
                      estimatedBytes: selectedDupSummary.bytes,
                    })
                  }
                  className="inline-flex items-center gap-2 rounded-xl bg-emerald-600 hover:bg-emerald-500 px-5 py-2.5 text-xs font-semibold text-white shadow-lg shadow-emerald-600/20 transition"
                >
                  <Trash2 className="h-4 w-4" />
                  {t.cleanSelectedBtn} ({formatBytes(selectedDupSummary.bytes)})
                </button>
              )}
            </div>

            {/* Duplicate Scan Controls */}
            <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4 space-y-3">
              <div className="flex flex-wrap items-center gap-2">
                {overview?.quickLocations.map((loc) => (
                  <button
                    key={loc.id}
                    onClick={() => {
                      setDupRoot(loc.path);
                      void handleRunDupScan(loc.path);
                    }}
                    className={`rounded-lg px-3 py-1.5 text-xs font-medium transition ${
                      dupRoot === loc.path
                        ? "bg-emerald-500/20 text-emerald-300 border border-emerald-500/40"
                        : "bg-slate-800 text-slate-300 hover:bg-slate-700"
                    }`}
                  >
                    {lang === "ru" ? loc.labelRu : loc.labelEn}
                  </button>
                ))}
              </div>

              <div className="flex flex-wrap items-center gap-3">
                <div className="flex-1 min-w-[220px] rounded-xl border border-slate-800 bg-slate-950 px-3.5 py-2 text-xs text-slate-300 truncate">
                  {dupRoot || "—"}
                </div>
                <button
                  onClick={async () => {
                    const picked = await pickFolderDialog(t.chooseFolder);
                    if (picked) {
                      setDupRoot(picked);
                      void handleRunDupScan(picked);
                    }
                  }}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-medium text-slate-200 hover:bg-slate-700 transition"
                >
                  <FolderOpen className="h-3.5 w-3.5" />
                  {t.chooseFolder}
                </button>

                <select
                  value={minDupKb}
                  onChange={(e) => setMinDupKb(Number(e.target.value))}
                  className="rounded-xl border border-slate-700 bg-slate-800 px-3 py-2 text-xs text-slate-200"
                >
                  <option value={10}>{t.minDupSize}: 10 KB</option>
                  <option value={100}>{t.minDupSize}: 100 KB</option>
                  <option value={1024}>{t.minDupSize}: 1 MB</option>
                  <option value={10240}>{t.minDupSize}: 10 MB</option>
                </select>

                <button
                  disabled={scanningDups || !dupRoot}
                  onClick={() => handleRunDupScan()}
                  className="inline-flex items-center gap-2 rounded-xl bg-emerald-500 hover:bg-emerald-400 px-4 py-2 text-xs font-semibold text-slate-950 transition disabled:opacity-50"
                >
                  {scanningDups ? (
                    <Loader2 className="h-4 w-4 animate-spin" />
                  ) : (
                    <Copy className="h-4 w-4" />
                  )}
                  {t.scanDuplicatesBtn}
                </button>
              </div>
            </div>

            {dupReport && (
              <div className="space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-800 bg-slate-900/60 px-4 py-3 text-xs">
                  <div className="text-slate-300">
                    {t.reclaimablePotential}:{" "}
                    <strong className="text-emerald-400 text-sm">
                      {formatBytes(dupReport.totalReclaimableBytes)}
                    </strong>{" "}
                    ({dupReport.groups.length} {t.groupsFound} • {t.scannedIn}{" "}
                    {dupReport.scanDurationMs} {t.ms})
                  </div>
                  {dupReport.groups.length > 0 && (
                    <div className="flex items-center gap-2">
                      <button
                        onClick={() => {
                          const copies = new Set<string>();
                          for (const g of dupReport.groups) {
                            for (const f of g.files) {
                              if (!f.keepOriginal) copies.add(f.path);
                            }
                          }
                          setSelectedDupPaths(copies);
                        }}
                        className="rounded-lg bg-slate-800 px-3 py-1.5 text-slate-200 hover:bg-slate-700 transition"
                      >
                        {t.autoSelectCopies}
                      </button>
                      <button
                        onClick={() => setSelectedDupPaths(new Set())}
                        className="rounded-lg px-3 py-1.5 text-slate-400 hover:bg-slate-800 hover:text-slate-200 transition"
                      >
                        {t.deselectAll}
                      </button>
                    </div>
                  )}
                </div>

                {dupReport.groups.length === 0 ? (
                  <div className="rounded-2xl border border-slate-800 bg-slate-900/40 p-10 text-center space-y-2">
                    <CheckCircle2 className="h-9 w-9 text-emerald-400 mx-auto" />
                    <div className="text-sm font-semibold text-white">
                      {t.noDuplicatesFound}
                    </div>
                  </div>
                ) : (
                  <div className="space-y-3">
                    {dupReport.groups.map((grp) => (
                      <div
                        key={grp.hash + grp.sizeBytes}
                        className="rounded-2xl border border-slate-800 bg-slate-900/60 overflow-hidden"
                      >
                        <div className="flex items-center justify-between border-b border-slate-800/80 bg-slate-950/60 px-4 py-2.5 text-xs">
                          <span className="font-mono text-[11px] text-slate-400">
                            BLAKE3: {grp.hash} • {formatBytes(grp.sizeBytes)} ×{" "}
                            {grp.files.length}
                          </span>
                          <span className="font-semibold text-emerald-400">
                            +{formatBytes(grp.reclaimableBytes)}
                          </span>
                        </div>
                        <div className="divide-y divide-slate-800/60">
                          {grp.files.map((file) => {
                            const checked = selectedDupPaths.has(file.path);
                            return (
                              <div
                                key={file.path}
                                onClick={() => {
                                  // Prevent selecting ALL copies in a group so at least 1 always remains!
                                  setSelectedDupPaths((prev) => {
                                    const next = new Set(prev);
                                    if (next.has(file.path)) {
                                      next.delete(file.path);
                                    } else {
                                      const selectedInGroup = grp.files.filter((f) =>
                                        next.has(f.path)
                                      ).length;
                                      if (selectedInGroup < grp.files.length - 1) {
                                        next.add(file.path);
                                      }
                                    }
                                    return next;
                                  });
                                }}
                                className="cursor-pointer flex items-center justify-between gap-3 px-4 py-2.5 hover:bg-slate-800/40 transition"
                              >
                                <div className="flex items-center gap-3 min-w-0">
                                  {checked ? (
                                    <CheckSquare className="h-4 w-4 text-emerald-400 shrink-0" />
                                  ) : file.keepOriginal ? (
                                    <Lock className="h-4 w-4 text-cyan-400 shrink-0" />
                                  ) : (
                                    <Square className="h-4 w-4 text-slate-500 shrink-0" />
                                  )}
                                  <div className="min-w-0">
                                    <div className="flex items-center gap-2">
                                      <span className="text-xs font-medium text-white truncate">
                                        {file.name}
                                      </span>
                                      <span
                                        className={`rounded px-1.5 py-0.5 text-[10px] font-semibold ${
                                          file.keepOriginal && !checked
                                            ? "bg-cyan-500/15 text-cyan-300"
                                            : "bg-slate-800 text-slate-300"
                                        }`}
                                      >
                                        {file.keepOriginal && !checked
                                          ? t.originalProtected
                                          : t.copyBadge}
                                      </span>
                                    </div>
                                    <div className="text-[11px] text-slate-500 truncate">
                                      {file.parentDir}
                                    </div>
                                  </div>
                                </div>

                                <button
                                  type="button"
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    void revealInFolder(file.path);
                                  }}
                                  className="rounded-lg bg-slate-800 p-1.5 text-slate-300 hover:bg-slate-700 hover:text-white transition shrink-0"
                                  title={t.revealInFolder}
                                >
                                  <ExternalLink className="h-3.5 w-3.5" />
                                </button>
                              </div>
                            );
                          })}
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}
          </div>
        )}
      </main>

      <ConfirmCleanModal
        open={pendingClean !== null}
        targetCount={pendingClean?.targets.length ?? 0}
        estimatedBytes={pendingClean?.estimatedBytes ?? 0}
        cleaning={cleaning}
        t={t}
        onCancel={() => setPendingClean(null)}
        onConfirm={handleConfirmClean}
      />
    </div>
  );
};

export default App;
