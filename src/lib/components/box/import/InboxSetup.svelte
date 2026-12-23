<script lang="ts">
  // First-time setup of the VM shared-folder inbox (docs/security.md#shared-folder-inbox): what to
  // share, how to mount it safely in the VM, then pick it here.
  import { createCopier } from '$lib/util/copier.svelte';

  interface Props {
    onchoose: () => void;
  }

  let { onchoose }: Props = $props();

  const copier = createCopier();
  const mountVbox =
    'sudo mkdir -p /mnt/htb-inbox && sudo mount -t vboxsf -o noexec,nosuid,nodev,uid=$(id -u),gid=$(id -g) htb-inbox /mnt/htb-inbox';
  const mountVmware =
    'sudo mkdir -p /mnt/htb-inbox && sudo vmhgfs-fuse .host:/htb-inbox /mnt/htb-inbox -o noexec,nosuid,nodev,allow_other';
</script>

<div class="setup">
  <p>
    The inbox is a <b>dedicated, empty folder</b> shared with your Parrot/Kali VM. Save scan output there (e.g.
    <code>-oX /mnt/htb-inbox/scan.xml</code>) and import it here. Never share your vault or a whole drive.
  </p>
  <ol>
    <li>Create a folder such as <code>E:\HTB-Inbox</code> and share only that folder with the VM, named <code>htb-inbox</code>. Turn off drag-and-drop.</li>
    <li>
      Mount it in the VM without execute permissions:
      <button class="cmd" onclick={() => copier.copy('vbox', mountVbox)}>{copier.is('vbox') ? 'copied' : 'VirtualBox command'}</button>
      <button class="cmd" onclick={() => copier.copy('vmw', mountVmware)}>{copier.is('vmw') ? 'copied' : 'VMware command'}</button>
    </li>
    <li>Choose the same folder here:</li>
  </ol>
  <button class="secondary" onclick={onchoose}>Choose inbox folder…</button>
</div>

<style>
  p,
  li {
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }
  ol {
    margin: 6px 0 10px;
    padding-left: 18px;
  }
  .cmd {
    margin: 4px 4px 0 0;
    padding: 3px 8px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .cmd:hover {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
</style>
