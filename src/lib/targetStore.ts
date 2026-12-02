import { writable } from "svelte/store";
import { api } from "./api";

export interface Target {
  id: string;
  name: string;
  description: string;
  gitUrl: string;
  branch: string;
}

export const targets = writable<Target[]>([]);
export const selectedSendTarget = writable<string>("");

// An error reading the destinations goes up to the page, which shows it.
export async function loadTargets(): Promise<Target[]> {
  const list = await api.invoke<Target[]>("list_targets");
  targets.set(list);
  return list;
}
