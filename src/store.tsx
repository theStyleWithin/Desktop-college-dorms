import { createContext, useContext } from "react";
import type { AppInfo, Character, Chat, Dorm, Folder, Frame, Persona, Room, SessionState, Settings, World } from "./api";

export type Route =
  | { page: "home" }
  | { page: "library" }
  | { page: "gallery" }
  | { page: "rooms"; edit?: number | "new"; /** the world a new room is made in, or the world being looked at */ world?: number | null }
  | { page: "notes" }
  | { page: "tokenator" }
  | { page: "transform" }
  | { page: "decor" }
  | { page: "lorebooks" }
  | { page: "playbooks"; edit?: string | "new" }
  | { page: "editor"; id: string | null }
  | { page: "chat"; chatId?: number }
  | { page: "settings"; tab?: string };

export interface Store {
  characters: Character[];
  chats: Chat[];
  dorms: Dorm[];
  rooms: Room[];
  /** folders of connected rooms */
  worlds: World[];
  folders: Folder[];
  personas: Persona[];
  /** Who you are in chats right now: the active persona, or your plain name and profile picture. */
  me: { name: string; avatar: string | null; frame: Frame | null; persona: Persona | null };
  settings: Settings;
  info: AppInfo | null;
  modelCount: number;
  go: (r: Route) => void;
  refresh: () => Promise<void>;
  setSettings: (s: Settings) => Promise<void>;
  session: SessionState;
  setSession: (s: SessionState) => void;
}

export const StoreCtx = createContext<Store>(null as unknown as Store);
export const useStore = () => useContext(StoreCtx);
