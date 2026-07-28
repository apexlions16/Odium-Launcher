import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MotionConfig } from "motion/react";
import { useState } from "react";
import { RouterProvider } from "react-router";

import { router } from "./router";
import { usePreferencesStore } from "../store/preferences";

export function App() {
  const reducedMotion = usePreferencesStore((state) => state.reducedMotion);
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

  return (
    <QueryClientProvider client={queryClient}>
      <MotionConfig reducedMotion={reducedMotion ? "always" : "user"}>
        <RouterProvider router={router} />
      </MotionConfig>
    </QueryClientProvider>
  );
}
