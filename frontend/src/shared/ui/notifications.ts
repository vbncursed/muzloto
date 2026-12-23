import { toast } from "sonner";

export const notificationLimit = 3;

export function notify(type: "success" | "error", message: string) {
  toast[type](message, { duration: type === "error" ? 4500 : 2200 });
  for (const oldest of toast.getToasts().slice(0, -notificationLimit)) {
    toast.dismiss(oldest.id);
  }
}
