import { request, RoomError, type Room } from "./api";
import { commandId, type Session } from "./lifecycle";
import { attempt, clearAttempt, attemptName, saveSession } from "./session";

export interface TicketData {
  id: string;
  secret: string;
  name: string;
}
export interface ReturnStatus {
  id: string;
  state: "PENDING" | "APPROVED" | "DECLINED";
  nameTaken?: boolean;
}
const key = (code: string) => "muzloto.return." + code;

export function savedReturn(code: string): TicketData | null {
  const raw = localStorage.getItem(key(code));
  return raw ? JSON.parse(raw) : null;
}
export function clearReturn(code: string, id: string) {
  if (savedReturn(code)?.id === id) localStorage.removeItem(key(code));
}
export function pendingRestoreName(code: string, ticket: TicketData) {
  return attemptName(code + "/" + ticket.id);
}
export async function requestReturn(code: string, name: string, recoveryCode: string) {
  const { token: secret, requestId } = attempt("return/" + code, name);
  try {
    const status = await request<ReturnStatus>("/" + code + "/returns", secret, {
      requestId,
      name,
      recoveryCode,
    });
    const ticket = { id: status.id, secret, name };
    localStorage.setItem(key(code), JSON.stringify(ticket));
    clearAttempt(secret);
    return { ticket, status };
  } catch (error) {
    if (error instanceof RoomError && error.status < 500) clearAttempt(secret);
    throw error;
  }
}
export function returnStatus(code: string, ticket: TicketData) {
  return request<ReturnStatus>("/" + code + "/returns/" + ticket.id, ticket.secret);
}
export function decideReturn(session: Session, id: string, decision: "APPROVE" | "DECLINE") {
  return request<Room>("/" + session.code + "/returns/" + id + "/decision", session.token, {
    decision,
    requestId: commandId(),
  });
}
export async function restore(code: string, ticket: TicketData, name: string) {
  const { token, requestId } = attempt(code + "/" + ticket.id, name);
  try {
    const room = await request<Room>("/" + code + "/join", token, {
      name,
      requestId,
      returnId: ticket.id,
      returnSecret: ticket.secret,
    });
    saveSession(code, token);
    clearReturn(code, ticket.id);
    return room;
  } catch (error) {
    if (error instanceof RoomError && error.status < 500) clearAttempt(token);
    throw error;
  }
}
