import React from "react";
import { useTranslation } from "react-i18next";
import { useSettingsStore } from "@/stores/settingsStore";
import {
  Settings2,
  Cpu,
  FolderSearch,
  Languages,
  Database,
  ExternalLink
} from "lucide-react";

export const WhisperLiveSettings: React.FC = () => {
  const { t } = useTranslation();
  const { settings, updateSetting } = useSettingsStore();

  if (!settings) return null;

  return (
    <div className="space-y-6">
      {/* Backend Selector */}
      <div className="flex items-center justify-between p-4 border rounded-lg bg-card">
        <div className="flex items-center gap-3">
          <Settings2 className="w-5 h-5 text-muted-foreground" />
          <div>
            <p className="font-medium">{t("settings.whisper_live.backend.title", "Backend Engine")}</p>
            <p className="text-sm text-muted-foreground">
              {t("settings.whisper_live.backend.description", "Optimized engine for your hardware")}
            </p>
          </div>
        </div>
        <select
          value={settings.whisper_live_backend}
          onChange={(e) => updateSetting("whisper_live_backend", e.target.value)}
          className="bg-background border rounded px-3 py-1 text-sm focus:ring-2 focus:ring-primary"
        >
          <option value="openvino">OpenVINO (Recommended)</option>
          <option value="faster_whisper">Faster-Whisper</option>
          <option value="tensorrt">TensorRT</option>
        </select>
      </div>

      {/* Model Name */}
      <div className="flex items-center justify-between p-4 border rounded-lg bg-card text-card-foreground">
        <div className="flex items-center gap-3">
          <Database className="w-5 h-5 text-muted-foreground" />
          <div>
            <p className="font-medium">{t("settings.whisper_live.model.title", "Inference Model")}</p>
            <p className="text-sm text-muted-foreground">
              {t("settings.whisper_live.model.description", "Exact path or name of the model")}
            </p>
          </div>
        </div>
        <input
          type="text"
          value={settings.whisper_live_model}
          onChange={(e) => updateSetting("whisper_live_model", e.target.value)}
          className="bg-background border rounded px-3 py-1 text-sm w-64 focus:ring-2 focus:ring-primary"
          placeholder="OpenVINO/whisper-medium-int8-ov"
        />
      </div>

      {/* CPU Threads */}
      <div className="flex items-center justify-between p-4 border rounded-lg bg-card">
        <div className="flex items-center gap-3">
          <Cpu className="w-5 h-5 text-muted-foreground" />
          <div>
            <p className="font-medium">{t("settings.whisper_live.threads.title", "CPU Threads")}</p>
            <p className="text-sm text-muted-foreground">
              {t("settings.whisper_live.threads.description", "Number of threads for inference")}
            </p>
          </div>
        </div>
        <input
          type="number"
          min="1"
          max="64"
          value={settings.whisper_live_threads}
          onChange={(e) => updateSetting("whisper_live_threads", parseInt(e.target.value))}
          className="bg-background border rounded px-3 py-1 text-sm w-20 focus:ring-2 focus:ring-primary"
        />
      </div>

      {/* Language Selector */}
      <div className="flex items-center justify-between p-4 border rounded-lg bg-card">
        <div className="flex items-center gap-3">
          <Languages className="w-5 h-5 text-muted-foreground" />
          <div>
            <p className="font-medium space-x-2">
              <span>{t("settings.whisper_live.language.title", "Language Override")}</span>
              {settings.whisper_live_language === null && (
                <span className="text-xs bg-muted px-2 py-0.5 rounded text-muted-foreground italic">Auto</span>
              )}
            </p>
            <p className="text-sm text-muted-foreground">
              {t("settings.whisper_live.language.description", "Force a specific language or leave empty for auto")}
            </p>
          </div>
        </div>
        <select
          value={settings.whisper_live_language || ""}
          onChange={(e) => updateSetting("whisper_live_language", e.target.value === "" ? null : e.target.value)}
          className="bg-background border rounded px-3 py-1 text-sm focus:ring-2 focus:ring-primary"
        >
          <option value="">Auto (None)</option>
          <option value="fr">Français</option>
          <option value="en">English</option>
          <option value="es">Español</option>
          <option value="de">Deutsch</option>
        </select>
      </div>

      {/* Cache Path */}
      <div className="p-4 border rounded-lg bg-card">
        <div className="flex items-center gap-3 mb-3">
          <FolderSearch className="w-5 h-5 text-muted-foreground" />
          <div>
            <p className="font-medium">{t("settings.whisper_live.cache.title", "Local Cache Path")}</p>
            <p className="text-sm text-muted-foreground">
              {t("settings.whisper_live.cache.description", "Where WhisperLive stores its weights")}
            </p>
          </div>
        </div>
        <div className="flex gap-2">
          <input
            type="text"
            value={settings.whisper_live_cache_path}
            onChange={(e) => updateSetting("whisper_live_cache_path", e.target.value)}
            className="flex-1 bg-background border rounded px-3 py-1 text-xs font-mono focus:ring-2 focus:ring-primary"
          />
        </div>
      </div>

      <div className="flex items-start gap-2 p-3 bg-muted/50 rounded-lg text-xs text-muted-foreground">
        <ExternalLink className="w-4 h-4 mt-0.5" />
        <p>
          Ces paramètres s'appliquent lors du redémarrage du moteur Whisper-Live.
          Assurez-vous que le chemin configuré contient `run_server.py`.
        </p>
      </div>
    </div>
  );
};
