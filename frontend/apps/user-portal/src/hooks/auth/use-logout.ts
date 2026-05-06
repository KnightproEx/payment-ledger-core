import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { getApiClient } from "@/api/client";

export const useLogout = () => {
  const client = useQueryClient();
  const navigate = useNavigate();
  return useMutation({
    mutationFn: async (): Promise<void> => {
      await getApiClient().api.authApi.logout();
    },
    onSuccess: () => {
      client.invalidateQueries({ queryKey: ["me"] });
      navigate({ to: "/login" });
    },
  });
};
