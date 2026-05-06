import axios, { type AxiosInstance } from "axios";
import { Configuration } from "./generated";
import * as Api from "./generated/api";

const createAxiosInstance = (baseUrl: string): AxiosInstance => {
  const instance = axios.create({
    baseURL: baseUrl,
    headers: {
      "Content-Type": "application/json",
    },
    withCredentials: true,
  });

  return instance;
};

export interface ApiClientConfig {
  baseUrl?: string;
  inactivityTimeoutMinutes?: number;
  absoluteTimeoutMinutes?: number;
  timeoutCountdownSeconds?: number;
}

let config: ApiClientConfig | null = null;

/** Returns the loaded config (available after loadApiConfig() resolves). */
export const getApiConfig = (): ApiClientConfig => {
  return config ?? {};
};

/**
 * Load configuration from `config.json`.
 *
 * @warning
 * This function **must** be called in `main.tsx` before bootstrapping the application or else the value from config.json won't be loaded.
 */
export async function loadApiConfig(): Promise<void> {
  if (config) return;

  // Use BASE_URL to support apps deployed at subpaths (e.g., /my-app/)
  // Vite sets this based on the `base` option in vite.config.ts
  const baseUrl = import.meta.env.BASE_URL || "/";
  const response = await fetch(`${baseUrl}config.json`);

  if (!response.ok) {
    throw new Error("Failed to load config");
  }

  try {
    config = await response.json();
  } catch {
    throw new Error("Invalid config.json format");
  }
}

let apiClientInstance: ApiClient | null = null;
export const getApiClient = () => {
  apiClientInstance ??= new ApiClient();
  return apiClientInstance;
};

export class ApiClient {
  public readonly api: {
    meApi: Api.MeApi;
    authApi: Api.AuthApi;
    walletApi: Api.WalletsApi;
    transactionApi: Api.TransactionsApi;
  };

  constructor() {
    const axios = createAxiosInstance("");
    const cfg = new Configuration({
      basePath: config?.baseUrl ?? "",
      baseOptions: { axios },
    });

    this.api = {
      meApi: new Api.MeApi(cfg, "", axios),
      authApi: new Api.AuthApi(cfg, "", axios),
      walletApi: new Api.WalletsApi(cfg, "", axios),
      transactionApi: new Api.TransactionsApi(cfg, "", axios),
    };
  }
}
