/* eslint-disable @next/next/no-html-link-for-pages -- static export uses plain anchors to avoid RSC prefetch 404s */

export const metadata = {
  title: "404",
  robots: { index: false, follow: false },
};

export default function NotFound() {
  return (
    <main className="not-found">
      <div className="not-found-inner">
        <p className="eyebrow">404</p>
        <h1>页面不存在</h1>
        <p className="not-found-en">Page not found</p>
        <p>
          这条路径没有对应的页面。
          <br />
          This path doesn&apos;t point to a page.
        </p>
        <div className="not-found-links">
          <a className="btn btn-primary" href="/zh/">
            返回中文首页
          </a>
          <a className="btn btn-ghost" href="/en/">
            Go to English home
          </a>
        </div>
      </div>
    </main>
  );
}
