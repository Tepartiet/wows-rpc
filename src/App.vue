<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { exists, UnwatchFn, watch } from "@tauri-apps/plugin-fs";
import { parseGameData, parseLocalToUnix, setActivity, setDefaultActivity } from "./Lib";
import { exit } from "@tauri-apps/api/app";

const DEBOUNCE_TIME = 10;
const TARGET_FILE = "tempArenaInfo.json";

const watchPath = ref<string | null>(null);
const settingsOpen = ref(false);
const isActive = ref(false);
const currentShip = ref<string | null>(null);
const sameShipCount = ref(0);
const debounceTimeLeft = ref(0);
const connecting = ref(false);

let intervalId: number | null;
let unwatch: UnwatchFn | null;
let previousShipId = 0;

function stopDebounce() {
  if (intervalId !== null) {
    clearInterval(intervalId)
    intervalId = null
  }
}

function startDebounce() {
  debounceTimeLeft.value = DEBOUNCE_TIME;

  intervalId = setInterval(() => {
    if (debounceTimeLeft.value > 1) {
      debounceTimeLeft.value -= 1;
    } else {
      debounceTimeLeft.value = 0;
      stopDebounce();
    }
  }, 1000)
}

async function onFileCreate(path: string) {
  const gameData = await parseGameData(path);
  if (!gameData) {
    await setActivity();
    return;
  }

  currentShip.value = gameData.ShipName;
  if (previousShipId !== gameData.ShipId) {
    sameShipCount.value = 0;
  }

  sameShipCount.value++;
  previousShipId = gameData.ShipId;

  const totalTime = parseLocalToUnix(gameData.Root.dateTime) + gameData.Root.duration;
  await setActivity(
    gameData.ShipName,
    gameData.ShipTier,
    gameData.Root.gameType,
    totalTime,
    sameShipCount.value
  );
}

async function start() {
  if (debounceTimeLeft.value > 0) return;

  const basePath = await invoke("get_folder") as string;
  if (!basePath) return;

  connecting.value = true;

  unwatch = await watch(
    basePath,
    async (event) => {
      if (event.type === "any" || event.type === "other") return;

      if ("create" in event.type) {
        for (const path of event.paths) {
          if (path.includes(TARGET_FILE)) {
            await onFileCreate(path);

            break;
          }
        }
      } else if ("remove" in event.type) {
        currentShip.value = null;
        await setDefaultActivity();
      }
    }
  );

  watchPath.value = basePath;
  invoke("start_client").then(async res => {
    if (res === null) {
      connecting.value = false;
      await stop();

      return;
    }

    const filePath = `${basePath}/${TARGET_FILE}`;
    if (await exists(filePath)) {
      await onFileCreate(filePath);
    } else {
      await setDefaultActivity();
    }

    isActive.value = true;
    connecting.value = false;
    startDebounce();
  });
}

async function stop() {
  if (debounceTimeLeft.value > 0) return;

  await invoke("stop_client");
  if (unwatch) unwatch();
  unwatch = null;
  isActive.value = false;
  watchPath.value = null;
  currentShip.value = null;

  startDebounce();
}
</script>

<template>
  <main class="w-screen h-screen flex flex-col">
    <header class="w-full h-13 bg-main-blue flex items-center justify-center relative">
      <button class="w-30 h-[80%] rounded-md bg-[#e10f2f] main-text text-2xl brightness-90 hover:brightness-100 hover:cursor-pointer transition"
        @click="async () => !isActive ? await start() : await stop()"
        :disabled="debounceTimeLeft > 0 || connecting"
      >{{ !isActive ? "START" : "STOP" }}</button>
      <img src="./assets/gear.png" alt="Gear icon" class="h-[50%] absolute right-4 hover:cursor-pointer hover:brightness-125 transition"
        @click="settingsOpen = true"
      >

      <p class="h-[50%] absolute left-3 main-text" v-show="debounceTimeLeft > 0 || connecting">{{ connecting ? "Connecting" : `${debounceTimeLeft}s` }}</p>
    </header>

    <div class="w-full h-full flex flex-col items-center bg-secondary-blue">
      <p class="mt-5 main-text text-xl text-slate-400">{{
        !isActive ? "Inactive" : currentShip ? "Currently playing:" : "In Port"
      }}</p>
      <p class="main-text text-2xl" v-if="isActive">{{ currentShip }}</p>

      <p class="mt-auto mr-auto p-1 main-text text-sm" v-if="watchPath !== null">{{ watchPath }}</p>
    </div>

    <!-- Settings panel -->
    <div class="fixed top-0 left-0 w-full h-full bg-secondary-blue flex flex-col gap-3" v-show="settingsOpen === true">
      <div class="h-15 mb-5 flex flex-row items-center justify-center relative">
        <img src="./assets/X.png" alt="X" class="h-5 m-2 absolute right-2 top-2 hover:cursor-pointer"
          @click="settingsOpen = false"
        >
        <p class="main-text text-2xl">SETTINGS</p>
      </div>

      <button class="settings-button main-text"
        @click="() => { stop(); invoke('select_folder'); }"
      >SET REPLAYS FOLDER</button>

      <button class="settings-button main-text"
        @click="async () => await exit(0)"
      >QUIT</button>
    </div>
  </main>
</template>
