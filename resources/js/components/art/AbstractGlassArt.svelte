<script lang="ts">
    interface Props {
        compact?: boolean;
        interactive?: boolean;
        class?: string;
    }

    let { compact = false, interactive = true, class: className = '' }: Props = $props();

    let container: HTMLDivElement | undefined = $state();
    let offsetX = $state(0);
    let offsetY = $state(0);
    let targetX = 0;
    let targetY = 0;
    let frameId: number | null = null;
    let prefersReducedMotion = false;

    function animate() {
        offsetX += (targetX - offsetX) * 0.08;
        offsetY += (targetY - offsetY) * 0.08;

        if (Math.abs(targetX - offsetX) > 0.01 || Math.abs(targetY - offsetY) > 0.01) {
            frameId = requestAnimationFrame(animate);
        } else {
            offsetX = targetX;
            offsetY = targetY;
            frameId = null;
        }
    }

    function schedule() {
        if (frameId === null && !prefersReducedMotion) {
            frameId = requestAnimationFrame(animate);
        }
    }

    function handlePointerMove(event: PointerEvent) {
        if (!interactive || !container || prefersReducedMotion || event.pointerType !== 'mouse') return;
        const rect = container.getBoundingClientRect();
        const nx = (event.clientX - rect.left) / rect.width - 0.5;
        const ny = (event.clientY - rect.top) / rect.height - 0.5;
        targetX = nx * 28;
        targetY = ny * 22;
        schedule();
    }

    function handlePointerLeave() {
        if (!interactive || prefersReducedMotion) return;
        targetX = 0;
        targetY = 0;
        schedule();
    }

    $effect(() => {
        const media = window.matchMedia('(prefers-reduced-motion: reduce)');
        prefersReducedMotion = media.matches;

        const onChange = (event: MediaQueryListEvent) => {
            prefersReducedMotion = event.matches;
            if (prefersReducedMotion) {
                targetX = 0;
                targetY = 0;
                offsetX = 0;
                offsetY = 0;
                if (frameId !== null) {
                    cancelAnimationFrame(frameId);
                    frameId = null;
                }
            }
        };

        media.addEventListener('change', onChange);

        return () => {
            media.removeEventListener('change', onChange);
            if (frameId !== null) {
                cancelAnimationFrame(frameId);
                frameId = null;
            }
        };
    });
</script>

<div
    bind:this={container}
    onpointermove={handlePointerMove}
    onpointerleave={handlePointerLeave}
    aria-hidden="true"
    style:--px="{offsetX.toFixed(2)}px"
    style:--py="{offsetY.toFixed(2)}px"
    class="glass-art relative overflow-hidden {compact ? 'rounded-2xl' : 'rounded-[28px]'} {className}"
>
    <!-- Soft layered atmospheric gradients -->
    <div class="glass-orb glass-orb-1"></div>
    <div class="glass-orb glass-orb-2"></div>
    <div class="glass-orb glass-orb-3"></div>

    <!-- Crisp sculpted translucent geometric ribbons and contour linework -->
    <svg
        viewBox="0 0 800 1000"
        preserveAspectRatio="xMidYMid slice"
        class="pointer-events-none absolute inset-0 h-full w-full"
    >
        <defs>
            <linearGradient id="cupcake-ribbon-a" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stop-color="var(--art-ribbon-a-start)" />
                <stop offset="55%" stop-color="var(--art-ribbon-a-mid)" />
                <stop offset="100%" stop-color="var(--art-ribbon-a-end)" />
            </linearGradient>
            <linearGradient id="cupcake-ribbon-b" x1="100%" y1="0%" x2="0%" y2="100%">
                <stop offset="0%" stop-color="var(--art-ribbon-b-start)" />
                <stop offset="100%" stop-color="var(--art-ribbon-b-end)" />
            </linearGradient>
            <linearGradient id="cupcake-ring" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stop-color="var(--art-ring-start)" />
                <stop offset="100%" stop-color="var(--art-ring-end)" />
            </linearGradient>
        </defs>

        <!-- Back sweeping translucent glass arc -->
        <g class="ribbon-layer-back">
            <path
                d="M-120,640 C90,410 310,270 590,340 C740,378 860,290 930,190 L930,620 C760,730 560,690 360,790 C190,875 40,940 -120,900 Z"
                fill="url(#cupcake-ribbon-b)"
            />
        </g>

        <!-- Central luminous ribbon -->
        <g class="ribbon-layer-mid">
            <path
                d="M-80,310 C150,150 380,290 540,470 C650,595 790,590 910,490 L910,770 C740,860 540,820 400,660 C230,465 80,455 -80,560 Z"
                fill="url(#cupcake-ribbon-a)"
            />
        </g>

        <!-- Crisp architectural contour rings -->
        <g class="ring-layer" fill="none" stroke="url(#cupcake-ring)">
            <circle cx="420" cy="490" r="210" stroke-width="1.25" />
            <circle cx="420" cy="490" r="295" stroke-width="0.9" stroke-opacity="0.65" />
            <ellipse
                cx="420"
                cy="490"
                rx="370"
                ry="190"
                stroke-width="1"
                stroke-opacity="0.5"
                transform="rotate(-24 420 490)"
            />
        </g>
    </svg>

    <!-- Subtle top specular edge highlight -->
    <div class="glass-specular pointer-events-none absolute inset-0 {compact ? 'rounded-2xl' : 'rounded-[28px]'}"></div>
</div>

<style>
    .glass-art {
        --art-bg-1: #e9eff8;
        --art-bg-2: #eef1f6;
        --art-bg-3: #dde6f5;
        --art-orb-1: rgb(0 113 227 / 0.34);
        --art-orb-2: rgb(90 200 250 / 0.36);
        --art-orb-3: rgb(118 110 245 / 0.24);
        --art-ribbon-a-start: rgb(255 255 255 / 0.62);
        --art-ribbon-a-mid: rgb(156 208 255 / 0.36);
        --art-ribbon-a-end: rgb(0 113 227 / 0.16);
        --art-ribbon-b-start: rgb(100 170 255 / 0.26);
        --art-ribbon-b-end: rgb(255 255 255 / 0.45);
        --art-ring-start: rgb(255 255 255 / 0.85);
        --art-ring-end: rgb(0 113 227 / 0.2);
        --art-specular: inset 0 1px 0 rgb(255 255 255 / 0.72), inset 0 0 0 1px rgb(255 255 255 / 0.4);

        background: linear-gradient(155deg, var(--art-bg-1) 0%, var(--art-bg-2) 52%, var(--art-bg-3) 100%);
    }

    @media (prefers-color-scheme: dark) {
        .glass-art {
            --art-bg-1: #070a12;
            --art-bg-2: #0c1220;
            --art-bg-3: #06080f;
            --art-orb-1: rgb(10 132 255 / 0.42);
            --art-orb-2: rgb(94 92 230 / 0.34);
            --art-orb-3: rgb(100 210 255 / 0.22);
            --art-ribbon-a-start: rgb(255 255 255 / 0.16);
            --art-ribbon-a-mid: rgb(10 132 255 / 0.24);
            --art-ribbon-a-end: rgb(94 92 230 / 0.1);
            --art-ribbon-b-start: rgb(100 210 255 / 0.18);
            --art-ribbon-b-end: rgb(255 255 255 / 0.04);
            --art-ring-start: rgb(255 255 255 / 0.32);
            --art-ring-end: rgb(10 132 255 / 0.1);
            --art-specular: inset 0 1px 0 rgb(255 255 255 / 0.14), inset 0 0 0 1px rgb(255 255 255 / 0.08);
        }
    }

    .glass-specular {
        box-shadow: var(--art-specular);
    }

    .glass-orb {
        position: absolute;
        border-radius: 9999px;
        filter: blur(68px);
        will-change: transform;
    }

    .glass-orb-1 {
        top: -12%;
        left: -10%;
        height: 62%;
        width: 68%;
        background: radial-gradient(circle, var(--art-orb-1) 0%, transparent 72%);
        transform: translate3d(calc(var(--px) * 0.7), calc(var(--py) * 0.7), 0);
        animation: drift-a 22s ease-in-out infinite alternate;
    }

    .glass-orb-2 {
        right: -16%;
        bottom: -10%;
        height: 66%;
        width: 72%;
        background: radial-gradient(circle, var(--art-orb-2) 0%, transparent 72%);
        transform: translate3d(calc(var(--px) * -0.55), calc(var(--py) * -0.55), 0);
        animation: drift-b 26s ease-in-out infinite alternate;
    }

    .glass-orb-3 {
        top: 30%;
        left: 22%;
        height: 48%;
        width: 56%;
        background: radial-gradient(circle, var(--art-orb-3) 0%, transparent 72%);
        transform: translate3d(calc(var(--px) * 0.35), calc(var(--py) * -0.35), 0);
        animation: drift-c 19s ease-in-out infinite alternate;
    }

    .ribbon-layer-back {
        transform-origin: 400px 520px;
        animation: float-ribbon-back 24s ease-in-out infinite alternate;
    }

    .ribbon-layer-mid {
        transform-origin: 420px 500px;
        animation: float-ribbon-mid 20s ease-in-out infinite alternate;
    }

    .ring-layer {
        transform-origin: 420px 490px;
        animation: rotate-rings 42s linear infinite;
    }

    @keyframes drift-a {
        from {
            translate: 0 0;
            scale: 1;
        }
        to {
            translate: 8% 10%;
            scale: 1.08;
        }
    }

    @keyframes drift-b {
        from {
            translate: 0 0;
            scale: 1.04;
        }
        to {
            translate: -10% -8%;
            scale: 0.96;
        }
    }

    @keyframes drift-c {
        from {
            translate: -4% 4%;
            opacity: 0.85;
        }
        to {
            translate: 6% -6%;
            opacity: 1;
        }
    }

    @keyframes float-ribbon-back {
        from {
            transform: translate3d(0, 0, 0) rotate(0deg);
        }
        to {
            transform: translate3d(18px, -20px, 0) rotate(2.5deg);
        }
    }

    @keyframes float-ribbon-mid {
        from {
            transform: translate3d(0, 0, 0) rotate(0deg);
        }
        to {
            transform: translate3d(-16px, 22px, 0) rotate(-3deg);
        }
    }

    @keyframes rotate-rings {
        from {
            transform: rotate(0deg);
        }
        to {
            transform: rotate(360deg);
        }
    }

    @media (prefers-reduced-motion: reduce) {
        .glass-orb-1,
        .glass-orb-2,
        .glass-orb-3,
        .ribbon-layer-back,
        .ribbon-layer-mid,
        .ring-layer {
            animation: none;
        }
    }
</style>
