import { lazy, Suspense } from "react";
import { createBrowserRouter } from "react-router";

import { RouteLoading } from "../components/feedback/RouteLoading";
import { AppShell } from "../components/layout/AppShell";
import { ErrorPage } from "../pages/ErrorPage";
import { HomePage } from "../pages/HomePage";

const CommunityPage = lazy(() =>
  import("../pages/CommunityPage").then((module) => ({
    default: module.CommunityPage,
  })),
);
const DownloadsPage = lazy(() =>
  import("../pages/DownloadsPage").then((module) => ({
    default: module.DownloadsPage,
  })),
);
const ExplorePage = lazy(() =>
  import("../pages/ExplorePage").then((module) => ({
    default: module.ExplorePage,
  })),
);
const LibraryPage = lazy(() =>
  import("../pages/LibraryPage").then((module) => ({
    default: module.LibraryPage,
  })),
);
const NewsPage = lazy(() =>
  import("../pages/NewsPage").then((module) => ({
    default: module.NewsPage,
  })),
);
const ProjectDetailPage = lazy(() =>
  import("../pages/ProjectDetailPage").then((module) => ({
    default: module.ProjectDetailPage,
  })),
);
const SettingsPage = lazy(() =>
  import("../pages/SettingsPage").then((module) => ({
    default: module.SettingsPage,
  })),
);
const SupportPage = lazy(() =>
  import("../pages/SupportPage").then((module) => ({
    default: module.SupportPage,
  })),
);

function withSuspense(element: React.ReactNode) {
  return <Suspense fallback={<RouteLoading />}>{element}</Suspense>;
}

export const router = createBrowserRouter([
  {
    path: "/",
    element: <AppShell />,
    errorElement: <ErrorPage />,
    children: [
      { index: true, element: <HomePage /> },
      { path: "library", element: withSuspense(<LibraryPage />) },
      { path: "explore", element: withSuspense(<ExplorePage />) },
      { path: "downloads", element: withSuspense(<DownloadsPage />) },
      { path: "news", element: withSuspense(<NewsPage />) },
      { path: "community", element: withSuspense(<CommunityPage />) },
      { path: "support", element: withSuspense(<SupportPage />) },
      { path: "settings", element: withSuspense(<SettingsPage />) },
      {
        path: "projects/:projectId",
        element: withSuspense(<ProjectDetailPage />),
      },
    ],
  },
]);
