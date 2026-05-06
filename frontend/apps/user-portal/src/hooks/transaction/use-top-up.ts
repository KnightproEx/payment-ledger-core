import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { toast } from "sonner";
import type { Types } from "@/api";
import { getApiClient } from "@/api/client";

export const useTopUp = () => {
  const client = useQueryClient();
  const navigate = useNavigate();
  return useMutation({
    mutationFn: async (values: Types.TopUpRequest): Promise<void> => {
      await getApiClient().api.transactionApi.topUp(values);
    },
    onSuccess: async () => {
      client.invalidateQueries({ queryKey: ["wallet"] });
      navigate({ to: "/home" });
    },
    onError: async (err) => {
      toast(err.message);
    },
  });
};
