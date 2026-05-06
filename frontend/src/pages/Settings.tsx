import { useEffect, useState } from "react";
import {
  ApiResponse,
  getAccount,
  getArchiveSettings,
  getModelBindings,
  getReaderSettings,
  listImportSources,
  listModels,
} from "@/lib/api";
import { SettingsClient } from "@/components/settings/settings-client";
import type {
  ImportSource,
  ModelBinding,
  ModelConfig,
  ReaderSettings,
  ShareEndpointConfig,
  User,
} from "@/types/store-types";
import type { ImportSourceWithStats } from "@/components/import/import-source-section";

type SettingsData = {
  user: User;
  modelConfigs: ModelConfig[];
  modelBindings: ModelBinding[];
  readerSettings?: ReaderSettings;
  shareEndpointConfig: ShareEndpointConfig;
  importSources: ImportSourceWithStats[];
};

export default function SettingsPage() {
  const [data, setData] = useState<SettingsData | null>(null);

  useEffect(() => {
    const load = async () => {
      try {
        const [accountRes, archiveRes, modelsRes, bindingsRes, readerRes, importRes] =
          await Promise.all([
            getAccount() as Promise<ApiResponse<User>>,
            getArchiveSettings() as Promise<ApiResponse<Partial<User>>>,
            listModels() as Promise<ApiResponse<ModelConfig[]>>,
            getModelBindings() as Promise<ApiResponse<ModelBinding[]>>,
            getReaderSettings() as Promise<ApiResponse<ReaderSettings>>,
            listImportSources() as Promise<ApiResponse<ImportSource[]>>,
          ]);

        const account = accountRes.data ?? {
          id: "local",
          email: "local@lumina.local",
          passwordHash: "",
          name: "本地用户",
          aggregateSchedule: "manual",
          createdAt: new Date().toISOString(),
        };
        const archive = archiveRes.data ?? {};

        setData({
          user: {
            ...account,
            archiveRetentionDays: archive.archiveRetentionDays ?? account.archiveRetentionDays,
            autoArchiveAfterDays: archive.autoArchiveAfterDays ?? account.autoArchiveAfterDays,
          },
          modelConfigs: modelsRes.data ?? [],
          modelBindings: bindingsRes.data ?? [],
          readerSettings: readerRes.data,
          shareEndpointConfig: {
            host: (account as any).share_host ?? "127.0.0.1",
            port: (account as any).share_port ?? 20261,
          },
          importSources: (importRes.data ?? []).map((source) => ({
            ...source,
            stats: {
              noteCount: (source as any).stats?.note_count ?? 0,
              imageCount: (source as any).stats?.image_count ?? 0,
              viewpointCount: (source as any).stats?.viewpoint_count ?? 0,
            },
          })),
        });
      } catch {
        setData({
          user: {
            id: "local",
            email: "local@lumina.local",
            passwordHash: "",
            name: "本地用户",
            aggregateSchedule: "manual",
            createdAt: new Date().toISOString(),
          },
          modelConfigs: [],
          modelBindings: [],
          shareEndpointConfig: { host: "127.0.0.1", port: 20261 },
          importSources: [],
        });
      }
    };
    void load();
  }, []);

  if (!data) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-base">
        <div className="text-sm text-muted">正在载入设置...</div>
      </div>
    );
  }

  return <SettingsClient {...data} />;
}
