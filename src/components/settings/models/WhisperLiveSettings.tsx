import React from "react";
import { useTranslation } from "react-i18next";
import { useSettingsStore } from "@/stores/settingsStore";
import { Select } from "../../ui/Select";
import { Input } from "../../ui/Input";
import { SettingContainer } from "../../ui/SettingContainer";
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
      <SettingContainer
        icon={<Settings2 className="w-5 h-5 text-logo-primary" />}
        label={t("settings.whisper_live.backend.title", "Backend Engine")}
        description={t("settings.whisper_live.backend.description", "Optimized engine for your hardware")}
      >
        <Select
          value={settings.whisper_live_backend}
          onValueChange={(val) => updateSetting("whisper_live_backend", val)}
          options={[
            { value: "openvino", label: "OpenVINO (Recommended)" },
            { value: "faster_whisper", label: "Faster-Whisper" },
            { value: "tensorrt", label: "TensorRT" },
          ]}
        />
      </SettingContainer>

      {/* Model Name */}
      <SettingContainer
        icon={<Database className="w-5 h-5 text-logo-primary" />}
        label={t("settings.whisper_live.model.title", "Inference Model")}
        description={t("settings.whisper_live.model.description", "Exact path or name of the model")}
      >
        <Input
          value={settings.whisper_live_model}
          onChange={(val) => updateSetting("whisper_live_model", val)}
          placeholder="OpenVINO/whisper-medium-int8-ov"
          className="w-64"
        />
      </SettingContainer>

      {/* CPU Threads */}
      <SettingContainer
        icon={<Cpu className="w-5 h-5 text-logo-primary" />}
        label={t("settings.whisper_live.threads.title", "CPU Threads")}
        description={t("settings.whisper_live.threads.description", "Number of threads for inference")}
      >
        <Input
          type="number"
          value={settings.whisper_live_threads.toString()}
          onChange={(val) => updateSetting("whisper_live_threads", parseInt(val) || 1)}
          className="w-24"
        />
      </SettingContainer>

      {/* Language Selector */}
      <SettingContainer
        icon={<Languages className="w-5 h-5 text-logo-primary" />}
        label={t("settings.whisper_live.language.title", "Language Override")}
        description={t("settings.whisper_live.language.description", "Force a specific language or leave empty for auto")}
      >
        <Select
          value={settings.whisper_live_language || ""}
          onValueChange={(val) => updateSetting("whisper_live_language", val === "" ? null : val)}
          options={[
            { value: "", label: "Auto (None)" },
            { value: "fr", label: "Français" },
            { value: "en", label: "English" },
            { value: "es", label: "Español" },
            { value: "de", label: "Deutsch" },
          ]}
        />
      </SettingContainer>

      {/* Cache Path */}
      <SettingContainer
        icon={<FolderSearch className="w-5 h-5 text-logo-primary" />}
        label={t("settings.whisper_live.cache.title", "Local Cache Path")}
        description={t("settings.whisper_live.cache.description", "Where WhisperLive stores its weights")}
      >
        <Input
          value={settings.whisper_live_cache_path}
          onChange={(val) => updateSetting("whisper_live_cache_path", val)}
          className="w-full font-mono text-xs"
        />
      </SettingContainer>

      <div className="flex items-start gap-2 p-3 text-xs italic border rounded-lg bg-logo-primary/5 border-logo-primary/10 text-text/60">
        <ExternalLink className="w-4 h-4 mt-0.5 text-logo-primary" />
        <p>
          Ces paramètres s'appliquent lors du redémarrage du moteur Whisper-Live.
          Assurez-vous que le chemin configuré contient `run_server.py`.
        </p>
      </div>
    </div>
  );
};
