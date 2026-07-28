import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MotionConfig } from "motion/react";
import { useEffect, useState } from "react";
import { RouterProvider } from "react-router";

import { router } from "./router";
import { usePreferencesStore } from "../store/preferences";

export function App() {
  const reducedMotion = usePreferencesStore((state) => state.reducedMotion);
  const hydratePreferences = usePreferencesStore((state) => state.hydrate);
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            staleTime: 60_000,
            retry: 1,
            refetchOnWindowFocus: false,
          },
        },
      }),
  );

  useEffect(() => {
    void hydratePreferences();
  }, [hydratePreferences]);

  return (
    <QueryClientProvider client={queryClient}>
      <MotionConfig reducedMotion={reducedMotion ? "always" : "user"}>
        <RouterProvider router={router} />
      </MotionConfig>
    </QueryClientProvider>
  );
}
