export type ProjectStatus =
  | "ready"
  | "installed"
  | "update"
  | "in-development"
  | "not-found";

export type LocalizationType =
  | "Türkçe Dublaj"
  | "Türkçe Altyazı"
  | "Tam Yerelleştirme";

export interface Project {
  id: string;
  title: string;
  shortTitle: string;
  description: string;
  longDescription: string;
  image: string;
  localizationType: LocalizationType;
  status: ProjectStatus;
  statusLabel: string;
  store: "Steam" | "Epic Games" | "GOG" | "Manual";
  storeLabel?: string;
  modVersion: string;
  supportedBuild: string;
  updatedAt: string;
  downloadSize: string;
  installedSize: string;
  progress?: number;
  official: boolean;
  trailerUrl?: string;
  storeUrl?: string;
}
