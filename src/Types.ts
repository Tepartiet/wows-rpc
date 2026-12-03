export interface ArenaInfo {
  gameType: BattleType;
  dateTime: string;
  duration: number;
  battleDuration: number;
  playerName: string;
  playerVehicle: string;
  vehicles: Array<Vehicle>;
}

export interface Vehicle {
  id: number;
  name: string;
  shipId: number;
  relation: Relation
}

export enum Relation {
  Player = 0,
  Ally = 1,
  Opponent = 2,
  DivisionAlly = 3
}

export interface Ship {
  cd: number;
  name: string;
  short_name: string;
  level: number;
  nation: string;
  class: ShipClass;
  is_premium: boolean;
  is_special: boolean;
}

enum ShipClass {
  Cruiser = "cruiser",
  Battleship = "battleship",
  Destroyer = "destroyer",
  Submarine = "submarine",
  AirCarrier = "aircarrier"
}

export type BattleType = "CooperativeBattle" | "RandomBattle" | "PVEBattle" | "RankedBattle" | "undefined";

export type Activity = "Idle" | {
  Type: BattleType,
  Data: ArenaInfo
}

export interface GameData {
  Root: ArenaInfo;
  PlayerVehicleId: number;
  ShipName: string;
  ShipId: number;
  ShipTier: number;
}
