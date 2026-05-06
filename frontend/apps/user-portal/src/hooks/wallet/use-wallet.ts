import { useQuery } from "@tanstack/react-query";
import { getApiClient } from "@/api/client";

export const useWalletBalance = () => {
  return useQuery({
    queryKey: ["wallet", "balance"],
    queryFn: () =>
      getApiClient()
        .api.walletApi.getBalance()
        .then((res) => res.data),
  });
};
