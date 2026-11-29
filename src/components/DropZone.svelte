<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import type { ComponentType } from "svelte";

  // The same zone on every page that takes files. It covers the section of the
  // page, under its toolbar (the element with data-page-toolbar) when it has
  // one: the sidebar, the banner and the buttons stay in sight. It takes no
  // clicks, so the drop reaches the window (onDragDropEvent of the page).
  export let icon: ComponentType;
  /** What dropping here does. */
  export let title: string;

  let zone: HTMLDivElement;
  let box = "";

  onMount(() => {
    const page = document.getElementById("main-scroll");
    if (!page) return;
    const toolbar = page.querySelector<HTMLElement>("[data-page-toolbar]");

    const place = () => {
      const area = page.getBoundingClientRect();
      const top = Math.max(area.top, toolbar ? toolbar.getBoundingClientRect().bottom : area.top) + 12;
      box = `top:${top}px;left:${area.left + 28}px;width:${area.width - 56}px;height:${area.bottom - top - 12}px`;
    };
    place();
    window.addEventListener("resize", place);

    // What lies under the zone is blurred itself: WebKitGTK does not draw
    // backdrop-filter on every system.
    const under: HTMLElement[] = [];
    if (toolbar) {
      for (let e = toolbar.nextElementSibling; e; e = e.nextElementSibling) under.push(e as HTMLElement);
    } else {
      under.push(...(Array.from(page.children) as HTMLElement[]).filter((e) => e !== zone));
    }
    for (const e of under) e.style.filter = "blur(4px)";

    return () => {
      window.removeEventListener("resize", place);
      for (const e of under) e.style.filter = "";
    };
  });
</script>

<div bind:this={zone} class="fixed z-30 rounded-xl bg-dark/75 pointer-events-none" style={box}>
  <div class="h-full w-full flex flex-col items-center justify-center gap-3 p-6 text-center rounded-xl border-2 border-dashed border-primary bg-primary/10">
    <svelte:component this={icon} size={56} class="text-primary" />
    <p class="max-w-[520px] text-[1.1rem] font-semibold text-text-bright">{title}</p>
    <p class="max-w-[440px] text-[0.82rem] text-text">{$_("drop.hint")}</p>
  </div>
</div>
