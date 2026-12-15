import { Button, Dialog } from "../components/ui";

/** Shown once: a short permission notice. */
export function FirstRun({ onAccept }: { onAccept: () => void }) {
  return (
    <Dialog title="Before you start" actions={<Button variant="primary" onClick={onAccept}>I understand</Button>}>
      <p className="t-small">Saathvan saves public posts to your computer. Please use it fairly.</p>
      <ul className="t-small t-secondary">
        <li>Download only what you own or have permission to use.</li>
        <li>Saathvan never bypasses DRM, paywalls or private accounts.</li>
        <li>Your downloads and history stay on this computer. There's no account and nothing passes through our servers.</li>
      </ul>
    </Dialog>
  );
}
