import { useQuery } from "@tanstack/react-query";
import { getApiClient } from "@/api/client";

export const useMe = () => {
  return useQuery({
    queryKey: ["me"],
    queryFn: () =>
      getApiClient()
        .api.meApi.getMe()
        .then((res) => res.data),
    retry: false,
  });
};
