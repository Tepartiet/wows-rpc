import { readTextFile } from "@tauri-apps/plugin-fs";
import { ArenaInfo, BattleType, GameData, Relation, Ship } from "./Types";
import { invoke } from "@tauri-apps/api/core";
import { fetch } from "@tauri-apps/plugin-http";

const INTERMISSION_TIME = 30;

export const tiers: Record<number, string> = {
  0: "",
  1: "I",
  2: "II",
  3: "III",
  4: "IV",
  5: "V",
  6: "VI",
  7: "VII",
  8: "VIII",
  9: "IX",
  10: "X",
  11: "★"
}

function getBattleType(battleType: BattleType) {
  switch (battleType) {
    case "CooperativeBattle": return "Co-op Battle";
    case "RandomBattle": return "Random Battle";
    case "PVEBattle": return "Operations";
    case "RankedBattle": return "Ranked"
    default: return "Unknown battle type";
  }
}

export function parseLocalToUnix(str: string): number {
  const [datePart, timePart] = str.split(" ");
  const [day, month, year] = datePart.split(".").map(Number);
  const [hours, minutes, seconds] = timePart.split(":").map(Number);

  // Uses the runtime environment's local timezone
  const date = new Date(year, month - 1, day, hours, minutes, seconds);
  return Math.floor(date.getTime() / 1000);
}

export async function parseGameData(path: string): Promise<GameData | null> {
  const content = await readTextFile(path);
  const parsed = JSON.parse(content) as ArenaInfo;

  const res = await fetch("https://clans.worldofwarships.eu/api/encyclopedia/vehicles_info/", { method: "GET" });
  if (!res.ok) return null;
  const shipDatabase = await res.json() as Record<number, Ship>;

  const plrVehicleId = parsed.vehicles.find(x => x.relation === Relation.Player)?.shipId;

  return plrVehicleId ? {
    Root: parsed,
    PlayerVehicleId: plrVehicleId,
    ShipName: shipDatabase[plrVehicleId].short_name,
    ShipId: shipDatabase[plrVehicleId].cd,
    ShipTier: shipDatabase[plrVehicleId].level
  } : null;
}

export async function setActivity(shipName: string = "Unknown ship", tier = 0, battleType: BattleType = "undefined", totalTime: number = -30, sameShipCount: number = 0) {
  invoke("set_activity", {
    name: `${tiers[tier]} ${shipName}`.trim(),
    state: getBattleType(battleType),
    endTime: totalTime + INTERMISSION_TIME,
    sameShipCount
  });
}

export async function setDefaultActivity() {
  await invoke("set_activity", { name: "World of Warships", state: "In Port", endTime: undefined, sameShipCount: undefined });
}
