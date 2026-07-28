import { z } from "zod";

import type { Project } from "../types/project";

const projectSchema = z.object({
  id: z.string().regex(/^[a-z0-9-]+$/),
  title: z.string().min(1),
  shortTitle: z.string().min(1),
  description: z.string().min(1),
  longDescription: z.string().min(1),
  image: z.string().startsWith("/"),
  localizationType: z.enum([
    "Türkçe Dublaj",
    "Türkçe Altyazı",
    "Tam Yerelleştirme",
  ]),
  status: z.enum([
    "ready",
    "installed",
    "update",
    "in-development",
    "not-found",
  ]),
  statusLabel: z.string().min(1),
  store: z.enum(["Steam", "Epic Games", "GOG"]),
  modVersion: z.string().min(1),
  supportedBuild: z.string().min(1),
  updatedAt: z.string().min(1),
  downloadSize: z.string().min(1),
  installedSize: z.string().min(1),
  progress: z.number().min(0).max(100).optional(),
  official: z.boolean(),
  trailerUrl: z.string().url().optional(),
  storeUrl: z.string().url().optional(),
});

const catalog = [
  {
    id: "miside",
    title: "MiSide Türkçe Dublaj",
    shortTitle: "MiSide",
    description:
      "Tüm karakter diyaloglarını oyunun atmosferini koruyan profesyonel Türkçe performanslarla deneyimle.",
    longDescription:
      "MiSide'ın psikolojik gerilim dünyası, Odium Studio tarafından hazırlanan resmî Türkçe dublajla yeniden seslendiriliyor. Paket, diyalog seslerini ve gerekli yerelleştirme eşlemelerini güvenli bir kurulum planında bir araya getirir.",
    image: "/projects/miside.jpg",
    localizationType: "Türkçe Dublaj",
    status: "ready",
    statusLabel: "Kuruluma hazır",
    store: "Steam",
    modVersion: "1.0.0",
    supportedBuild: "Steam 1.4.2",
    updatedAt: "24 Temmuz 2026",
    downloadSize: "2,8 GB",
    installedSize: "4,1 GB",
    official: true,
    trailerUrl: "https://www.youtube.com/watch?v=No7ZsdttACM",
    storeUrl: "https://store.steampowered.com/app/2527500/MiSide/",
  },
  {
    id: "outlast",
    title: "Outlast Türkçe Dublaj",
    shortTitle: "Outlast",
    description:
      "Mount Massive'ın karanlık koridorlarını tamamen Türkçe seslendirilmiş hikâyeyle keşfet.",
    longDescription:
      "Outlast için hazırlanan topluluk Türkçe dublaj paketi, hikâye diyaloglarını ve çevresel ses kayıtlarını kapsar. Bu Faz 1 kataloğunda kurulum durumu örnek veri olarak gösterilir.",
    image: "/projects/outlast.jpg",
    localizationType: "Türkçe Dublaj",
    status: "installed",
    statusLabel: "Dublaj kurulu",
    store: "Steam",
    modVersion: "1.3.1",
    supportedBuild: "Steam 1.0.12046",
    updatedAt: "19 Temmuz 2026",
    downloadSize: "1,6 GB",
    installedSize: "2,2 GB",
    official: false,
    trailerUrl: "https://www.youtube.com/watch?v=7k13W453gDk",
  },
  {
    id: "fnaf-security-breach",
    title: "Five Nights at Freddy's Security Breach Türkçe Dublaj",
    shortTitle: "FNAF Security Breach",
    description:
      "Mega Pizzaplex macerası için geliştirilmekte olan kapsamlı Türkçe dublaj projesi.",
    longDescription:
      "Gregory ve Glamrock Freddy'nin Mega Pizzaplex macerasını Türkçe seslendirmeyle buluşturan fan projesi. Proje geliştirme aşamasında olduğu için kurulum eylemi yayınlanana kadar kapalıdır.",
    image: "/projects/fnafsb.jpg",
    localizationType: "Türkçe Dublaj",
    status: "in-development",
    statusLabel: "Geliştiriliyor",
    store: "Epic Games",
    modVersion: "0.8.0-beta",
    supportedBuild: "Uyumluluk hazırlanıyor",
    updatedAt: "16 Temmuz 2026",
    downloadSize: "Bekleniyor",
    installedSize: "Bekleniyor",
    official: false,
    trailerUrl: "https://www.youtube.com/watch?v=HMoUNqrjSrA",
  },
  {
    id: "poppy-playtime",
    title: "Poppy Playtime Bölüm 1 Türkçe Dublaj",
    shortTitle: "Poppy Playtime",
    description:
      "Playtime Co. fabrikasının ilk bölümünü Türkçe seslendirmeyle yeniden yaşa.",
    longDescription:
      "Poppy Playtime Bölüm 1 için hazırlanan Türkçe dublaj projesi. Örnek durumda oyun bulunamadığı için launcher doğrulanmış bir oyun klasörü bekler.",
    image: "/projects/ppch1.jpg",
    localizationType: "Türkçe Dublaj",
    status: "not-found",
    statusLabel: "Oyun bulunamadı",
    store: "Epic Games",
    modVersion: "1.1.0",
    supportedBuild: "UE4 ve UE5",
    updatedAt: "10 Temmuz 2026",
    downloadSize: "980 MB",
    installedSize: "1,4 GB",
    official: false,
    trailerUrl: "https://www.youtube.com/watch?v=PnSaYxlirFw",
  },
  {
    id: "outlast-whistleblower",
    title: "Outlast Whistleblower Türkçe Dublaj",
    shortTitle: "Whistleblower",
    description:
      "Waylon Park'ın hikâyesini Türkçe dublajla tamamlayan genişleme paketi.",
    longDescription:
      "Outlast Whistleblower DLC içeriğinin Türkçe seslendirme projesi. Örnek katalogda güncelleme bekleyen kurulu bir paket durumunu temsil eder.",
    image: "/projects/outlast-whistleblower.jpg",
    localizationType: "Türkçe Dublaj",
    status: "update",
    statusLabel: "Güncelleme var",
    store: "GOG",
    modVersion: "1.2.0",
    supportedBuild: "GOG 1.0.12046",
    updatedAt: "7 Temmuz 2026",
    downloadSize: "420 MB",
    installedSize: "760 MB",
    progress: 0,
    official: false,
    trailerUrl: "https://www.youtube.com/watch?v=Q5P7tgc9Rfc",
  },
  {
    id: "bendy-ink-machine",
    title: "Bendy ve Mürekkep Makinesi Türkçe Dublaj",
    shortTitle: "Bendy",
    description:
      "Joey Drew Studios'un mürekkep dolu dünyasını Türkçe karakter sesleriyle keşfet.",
    longDescription:
      "Bendy and the Ink Machine'ın tüm bölümlerini kapsayan Türkçe seslendirme projesi. Örnek durumda oyun kurulumu bulunmuş ve paket kuruluma hazırdır.",
    image: "/projects/bendy-ink-machine.jpg",
    localizationType: "Türkçe Dublaj",
    status: "ready",
    statusLabel: "Kuruluma hazır",
    store: "Steam",
    modVersion: "2.0.1",
    supportedBuild: "Steam 1.5.0",
    updatedAt: "1 Temmuz 2026",
    downloadSize: "1,9 GB",
    installedSize: "2,6 GB",
    official: false,
    trailerUrl: "https://www.youtube.com/watch?v=pLe-1FD6Gzo",
  },
] satisfies Project[];

export const projects = z.array(projectSchema).parse(catalog) as Project[];

export function getProject(projectId: string | undefined) {
  return projects.find((project) => project.id === projectId);
}

