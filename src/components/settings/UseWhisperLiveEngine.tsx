import React from "react";
import { useTranslation } from "react-i18next";
import { useSettings } from "@/hooks/useSettings";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { Activity } from "lucide-react";

interface UseWhisperLiveEngineProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const UseWhisperLiveEngine: React.FC<UseWhisperLiveEngineProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();

    const enabled = getSetting("use_whisper_live_engine") || false;

    return (
      <ToggleSwitch
        checked={enabled}
        onChange={(val) => updateSetting("use_whisper_live_engine", val)}
        isUpdating={isUpdating("use_whisper_live_engine")}
        label={t("settings.experimental.whisper_live.title", "Utiliser le moteur Whisper-Live")}
        description={t(
          "settings.experimental.whisper_live.description",
          "Active le bridge haute performance Whisper-Live (OpenVINO/TensorRT)."
        )}
        icon={<Activity className="w-5 h-5" />}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  }
);
