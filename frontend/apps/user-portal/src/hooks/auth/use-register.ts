import { useMutation } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { toast } from "sonner";
import type { Types } from "@/api";
import { getApiClient } from "@/api/client";

export const useRegister = () => {
  const navigate = useNavigate();
  return useMutation({
    mutationFn: async (
      values: Types.RegisterRequest,
    ): Promise<Types.TokenResponse> => {
      const response = await getApiClient().api.authApi.register(values);
      return response.data;
    },
    onSuccess: async () => {
      navigate({ to: "/" });
    },
    onError: async (err) => {
      toast(err.message);
    },
  });
};
