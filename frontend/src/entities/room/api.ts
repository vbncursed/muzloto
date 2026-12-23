export interface Room {
  code: string;
  players: string[];
}

const base = "/api/v1/rooms";

export class RoomError extends Error {
  constructor(public status: number) {
    super(
      {
        400: "Проверьте имя и код комнаты.",
        404: "Комната не найдена. Проверьте код.",
        409: "Это имя уже занято. Выберите другое.",
      }[status] ?? "Нет связи с сервером. Попробуйте ещё раз.",
    );
  }
}

async function request(path: string, name?: string, requestId?: string): Promise<Room> {
  const response = await fetch(base + path, {
    method: name === undefined ? "GET" : "POST",
    headers: { "Content-Type": "application/json" },
    body: name === undefined ? undefined : JSON.stringify({ name, requestId }),
    signal: AbortSignal.timeout(6000),
    cache: "no-store",
  });
  if (!response.ok) throw new RoomError(response.status);
  return response.json();
}

export const createRoom = (name: string, requestId: string) => request("", name, requestId);
export const joinRoom = (code: string, name: string, requestId: string) =>
  request("/" + code + "/join", name, requestId);
export const getRoom = (code: string) => request("/" + code);
