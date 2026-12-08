// Static package repository in front of an R2 bucket.
// Pure passthrough: /<key> -> bucket /<key>, so the same object layout works
// unchanged if this Worker is later replaced by an R2 custom domain.

const IMMUTABLE = (k) =>
  k.startsWith("pool/") ||
  k.startsWith("Packages/") ||
  /^arch\/[^/]+\/.*\.pkg\.tar\.(zst|xz)$/.test(k);
const METADATA = (k) =>
  k.startsWith("dists/") ||
  /^el\/[^/]+\/repodata\//.test(k) ||
  /^arch\/[^/]+\/aztek\.(db|files)/.test(k);

export default {
  async fetch(request, env) {
    const method = request.method;
    if (method !== "GET" && method !== "HEAD") {
      return new Response("Method Not Allowed\n", {
        status: 405,
        headers: { allow: "GET, HEAD" },
      });
    }

    const url = new URL(request.url);
    let key;
    try {
      key = decodeURIComponent(url.pathname.replace(/^\/+/, ""));
    } catch {
      return new Response("Bad Request\n", { status: 400 });
    }
    if (!key || key.includes("..")) {
      return new Response("Not Found\n", { status: 404 });
    }

    // Only ask R2 for a range when the client actually sent one. Passing the
    // headers unconditionally makes a plain GET come back as 206.
    const hasRange = request.headers.has("range");
    const object =
      method === "HEAD"
        ? await env.REPO.head(key)
        : await env.REPO.get(key, hasRange ? { range: request.headers } : undefined);

    if (!object) return new Response("Not Found\n", { status: 404 });

    const headers = new Headers();
    object.writeHttpMetadata(headers);
    headers.set("etag", object.httpEtag);
    headers.set("accept-ranges", "bytes");
    headers.set("x-content-type-options", "nosniff");
    headers.set(
      "cache-control",
      IMMUTABLE(key)
        ? "public, max-age=31536000, immutable"
        : METADATA(key)
          ? "public, max-age=60, must-revalidate"
          : "public, max-age=300",
    );

    if (method === "HEAD") {
      headers.set("content-length", String(object.size));
      return new Response(null, { headers });
    }

    // R2 sets `range` even for a full read (it can describe the whole object), so a
    // partial response is decided by the request, not by the presence of `range`.
    if (hasRange && object.range) {
      const r = object.range;
      const start = r.offset ?? r.start;
      const len = r.length ?? (r.end - r.start + 1);
      headers.set("content-range", `bytes ${start}-${start + len - 1}/${object.size}`);
      headers.set("content-length", String(len));
      return new Response(object.body, { status: 206, headers });
    }

    headers.set("content-length", String(object.size));
    return new Response(object.body, { status: 200, headers });
  },
};
