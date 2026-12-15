/** @type {import('next').NextConfig} */
const nextConfig = {
  // A static site: no server code, nothing proxied, nothing downloaded here.
  output: "export",
  images: { unoptimized: true },
};

export default nextConfig;
