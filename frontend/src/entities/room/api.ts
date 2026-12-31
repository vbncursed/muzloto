import type { GameView } from "./game";
import {
  attempt,
  clearAttempt,
  browserId,
  recordDeparture,
  forgetSession,
  loadSession,
  saveSession,
} from "./session";

export interface Player {
  id: string;
  name: string;
}
export type Access = "OPEN" | "CLOSED";
export interface PendingReturn {
  id: string;
  name: string;
  createdAt: string;
}
export interface Room {
  game: GameView;
  access: Access;
  pendingReturns?: PendingReturn[];
  code: string;
  members: Player[];
  selfId: string;
  hostId: string;
}

export type Action = "REMOVE" | "BLOCK";
const base = "/api/v1/rooms";
const reasons: Record<string, string> = {
  ALREADY_DRAWN: "Этот номер уже засчитан.",
  INVALID_DRAW: "Проверьте номер бочонка и режим игры.",
  NOT_READY: "Дождитесь, пока все игроки выберут карточки.",
  MUSIC_MISSING: "Музыка недоступна. Проверьте файлы на сервере.",
  CARD_TAKEN: "Эту карточку уже выбрали. Выберите другую.",
  INVALID_CARD: "Выберите карточку от 1 до 40.",
  GAME_ACTIVE: "Игра уже началась.",
  ROOM_FULL: "В комнате уже 40 игроков.",
  STALE_GAME: "Игра обновилась. Повторите действие.",
  INVALID_PHASE: "Сейчас это действие недоступно.",
  HOST_ONLY: "Это действие доступно только ведущему.",
  PLAYER_ONLY: "Это действие доступно только игрокам.",
  ROOM_ENDED: "Комната больше не существует.",
  LEFT: "Вы вышли из комнаты.",
  JOIN_CLOSED: "Ведущий временно закрыл вход.",
  RETURN_DENIED: "Проверьте прежнее имя и персональный код.",
  RETURN_EXISTS: "Заявка уже отправлена с другого устройства.",
  RETURN_EXPIRED: "Заявка больше не действует.",
  RETURN_DECIDED: "Заявка уже рассмотрена.",
  STALE_LEAVE: "Откройте окно выхода заново.",
  TOO_MANY_ATTEMPTS: "Слишком много попыток. Подождите минуту.",
  BLOCKED: "Вход в эту комнату заблокирован",
  REMOVED: "Вас удалили из комнаты",
  ALREADY_JOINED: "Вы уже в этой комнате.",
};
const messages: Record<number, string> = {
  400: "Проверьте имя и код комнаты.",
  401: "Сессия истекла. Войдите снова.",
  403: "Недостаточно прав.",
  404: "Комната не найдена. Проверьте код.",
  409: "Это имя уже занято. Выберите другое.",
};
export class RoomError extends Error {
  constructor(
    public status: number,
    public reason?: string,
  ) {
    super(
      (reason && reasons[reason]) ||
        messages[status] ||
        "Нет связи с сервером. Попробуйте ещё раз.",
    );
  }
}

export async function request<T = Room>(path: string, token?: string, body?: object): Promise<T> {
  const response = await fetch(base + path, {
    method: body ? "POST" : "GET",
    headers: {
      "Content-Type": "application/json",
      ...(token ? { Authorization: "Bearer " + token } : {}),
      "x-browser-id": browserId(),
    },
    body: body ? JSON.stringify(body) : undefined,
    signal: AbortSignal.timeout(6000),
    cache: "no-store",
  });
  if (!response.ok) {
    const error = await response.json().catch(() => null);
    throw new RoomError(response.status, error?.message);
  }
  return response.json();
}

async function enter(code: string, name: string) {
  const { requestId, token } = attempt(code, name);
  try {
    const room = await request(code ? "/" + code + "/join" : "", token, { name, requestId });
    saveSession(room.code, token);
    return room;
  } catch (error) {
    if (error instanceof RoomError && [400, 401, 403, 404, 409].includes(error.status))
      clearAttempt(token);
    throw error;
  }
}

export const createRoom = (name: string) => enter("", name);

export async function getRoom(code: string, session = loadSession(code)) {
  if (!session) throw new RoomError(401);
  try {
    return await request("/" + code, session.token);
  } catch (error) {
    if (error instanceof RoomError && error.reason === "LEFT") recordDeparture(code, session.token);
    else if (error instanceof RoomError && [401, 403, 404].includes(error.status))
      forgetSession(code, session.token, error.reason === "ROOM_ENDED");
    throw error;
  }
}

export async function joinRoom(code: string, name: string) {
  if (loadSession(code)) {
    try {
      return await getRoom(code);
    } catch (error) {
      if (!(error instanceof RoomError && error.status === 401)) throw error;
    }
  }
  return enter(code, name);
}

export async function moderatePlayer(code: string, playerId: string, action: Action) {
  const session = loadSession(code);
  if (!session) throw new RoomError(401);
  return request("/" + code + "/players/" + playerId + "/moderate", session.token, { action });
}
