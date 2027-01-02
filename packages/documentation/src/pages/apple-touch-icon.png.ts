import type { APIRoute } from 'astro';
import sharp from 'sharp';
import logo from '../assets/logo.svg?raw';

export const GET: APIRoute = async () => {
  const icon = await sharp(Buffer.from(logo))
    .resize(124, 124, { fit: 'contain', background: '#eff2f6' })
    .extend({ top: 28, bottom: 28, left: 28, right: 28, background: '#eff2f6' })
    .flatten({ background: '#eff2f6' })
    .png()
    .toBuffer();
  return new Response(new Uint8Array(icon), { headers: { 'Content-Type': 'image/png' } });
};
