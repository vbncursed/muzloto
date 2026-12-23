import styles from "./home-page.module.css";

export function HomePage() {
  return (
    <main className={styles.desktop}>
      <section className={styles.window} aria-labelledby="page-title">
        <h1 id="page-title">Музлото</h1>
      </section>
    </main>
  );
}
