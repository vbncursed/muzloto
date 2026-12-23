import { request, RoomError, type Room, type Access } from "./api";
import { forgetSession, randomHex } from "./session";

export interface Session {
  code: string;
  token: string;
}
export interface Draft {
  leaveId: string;
  recoveryCode: string;
}

export function message(error: unknown) {
  return error instanceof RoomError ? error.message : "Нет связи с сервером. Попробуйте ещё раз.";
}

export const commandId = () => randomHex(16);

export function setRoomAccess(session: Session, access: Access, requestId: string) {
  return request<Room>("/" + session.code + "/access", session.token, { access, requestId });
}

export function prepareLeave(session: Session, requestId: string) {
  return request<Draft>("/" + session.code + "/leave/prepare", session.token, { requestId });
}

export async function leaveRoom(session: Session, leaveId: string, requestId: string) {
  await request<{ status: string }>("/" + session.code + "/leave", session.token, {
    leaveId,
    requestId,
  });
  forgetSession(session.code, session.token);
}

export async function endRoom(session: Session, requestId: string) {
  await request<{ status: string }>("/" + session.code + "/end", session.token, { requestId });
  forgetSession(session.code, session.token, true);
}

export function roomAccess(code: string) {
  return request<{ access: Access }>("/" + code + "/access");
}
