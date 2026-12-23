import type { ReactNode } from "react";
import styles from "./ticket.module.css";

export function Ticket({ children }: { children: ReactNode }) {
  return (
    <main className={styles.desktop}>
      <div className={styles.snow} aria-hidden="true" />
      <section className={styles.ticket}>
        <header>
          <div className={styles.edition}>Новогодний выпуск</div>
          <h1>Музлото</h1>
        </header>
        {children}
        <div id="room-dialogs" />
      </section>
    </main>
  );
}
