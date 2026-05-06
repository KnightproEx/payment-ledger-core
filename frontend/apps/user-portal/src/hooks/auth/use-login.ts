import { useMutation } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { toast } from "sonner";
import type { Types } from "@/api";
import { getApiClient } from "@/api/client";

export const useLogin = () => {
  const navigate = useNavigate();
  return useMutation({
    mutationFn: async (
      values: Types.LoginRequest,
    ): Promise<Types.TokenResponse> => {
      const response = await getApiClient().api.authApi.login(values);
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
