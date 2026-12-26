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
        targetX = nx * 24;
        targetY = ny * 20;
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
    class="art-stage relative overflow-hidden {compact ? 'rounded-2xl' : 'rounded-[28px]'} {className}"
>
    <!-- Soft luminous base wash -->
    <div class="art-ambient art-ambient-iris"></div>
    <div class="art-ambient art-ambient-rose"></div>
    <div class="art-ambient art-ambient-sky"></div>

    <!-- Crisp sculpted translucent geometry with explicit gradient stops -->
    <svg
        viewBox="0 0 800 960"
        preserveAspectRatio="xMidYMid slice"
        class="pointer-events-none absolute inset-0 h-full w-full"
    >
        <defs>
            <!-- Sculpted Iris Sphere -->
            <radialGradient id="c-sphere-iris" cx="32%" cy="28%" r="72%">
                <stop offset="0%" stop-color="#ffffff" stop-opacity="0.98" />
                <stop offset="28%" stop-color="#c4b5fd" stop-opacity="0.95" />
                <stop offset="62%" stop-color="#6366f1" stop-opacity="0.92" />
                <stop offset="100%" stop-color="#4338ca" stop-opacity="0.96" />
            </radialGradient>

            <!-- Sculpted Rose Glass Sphere -->
            <radialGradient id="c-sphere-rose" cx="35%" cy="28%" r="70%">
                <stop offset="0%" stop-color="#ffffff" stop-opacity="0.98" />
                <stop offset="30%" stop-color="#fecdd3" stop-opacity="0.96" />
                <stop offset="68%" stop-color="#fb7185" stop-opacity="0.9" />
                <stop offset="100%" stop-color="#e11d48" stop-opacity="0.88" />
            </radialGradient>

            <!-- Sculpted Sky Pearl Sphere -->
            <radialGradient id="c-sphere-sky" cx="30%" cy="24%" r="72%">
                <stop offset="0%" stop-color="#ffffff" stop-opacity="1" />
                <stop offset="38%" stop-color="#bae6fd" stop-opacity="0.94" />
                <stop offset="76%" stop-color="#38bdf8" stop-opacity="0.88" />
                <stop offset="100%" stop-color="#0284c7" stop-opacity="0.82" />
            </radialGradient>

            <!-- Sweeping Frosted Ribbon A -->
            <linearGradient id="c-ribbon-main" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stop-color="#818cf8" stop-opacity="0.72" />
                <stop offset="48%" stop-color="#c084fc" stop-opacity="0.58" />
                <stop offset="100%" stop-color="#fb7185" stop-opacity="0.55" />
            </linearGradient>

            <!-- Sweeping Glass Ribbon B -->
            <linearGradient id="c-ribbon-glass" x1="100%" y1="0%" x2="0%" y2="100%">
                <stop offset="0%" stop-color="#ffffff" stop-opacity="0.92" />
                <stop offset="52%" stop-color="#e0e7ff" stop-opacity="0.62" />
                <stop offset="100%" stop-color="#bae6fd" stop-opacity="0.48" />
            </linearGradient>

            <!-- Pill Arch Gradient -->
            <linearGradient id="c-arch" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stop-color="#ffffff" stop-opacity="0.88" />
                <stop offset="50%" stop-color="#e0e7ff" stop-opacity="0.75" />
                <stop offset="100%" stop-color="#fce7f3" stop-opacity="0.65" />
            </linearGradient>

            <!-- Precision Ring Stroke -->
            <linearGradient id="c-ring-stroke" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" stop-color="#4f46e5" stop-opacity="0.48" />
                <stop offset="50%" stop-color="#ffffff" stop-opacity="0.85" />
                <stop offset="100%" stop-color="#f43f5e" stop-opacity="0.38" />
            </linearGradient>

            <!-- Soft Ground Shadows -->
            <radialGradient id="c-shadow" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#312e81" stop-opacity="0.22" />
                <stop offset="100%" stop-color="#312e81" stop-opacity="0" />
            </radialGradient>
        </defs>

        <!-- Subtle precision dot matrix behind hero forms -->
        <g fill="#4f46e5" fill-opacity="0.12">
            {#each [120, 200, 280, 360, 440, 520, 600, 680] as x (x)}
                {#each [120, 200, 280, 360, 440, 520, 600, 680, 760, 840] as y (y)}
                    <circle cx={x} cy={y} r="1.6" />
                {/each}
            {/each}
        </g>

        <!-- Sweeping vibrant silk ribbon (back layer) -->
        <g class="layer-ribbon-back">
            <path
                d="M -60 680 C 120 440, 280 710, 470 500 C 610 345, 720 380, 880 210 L 880 390 C 710 560, 595 520, 465 660 C 275 865, 110 610, -60 830 Z"
                fill="url(#c-ribbon-main)"
            />
        </g>

        <!-- Precision orbital rings -->
        <g class="layer-orbit" fill="none">
            <ellipse
                cx="400"
                cy="470"
                rx="300"
                ry="120"
                stroke="url(#c-ring-stroke)"
                stroke-width="1.6"
                transform="rotate(-24 400 470)"
            />
            <ellipse
                cx="400"
                cy="470"
                rx="235"
                ry="235"
                stroke="#ffffff"
                stroke-opacity="0.72"
                stroke-width="1.4"
                stroke-dasharray="10 14"
            />
            <circle cx="400" cy="470" r="165" stroke="#4f46e5" stroke-opacity="0.16" stroke-width="1.2" />
        </g>

        <!-- Soft depth shadows under central shapes -->
        <ellipse cx="400" cy="690" rx="180" ry="26" fill="url(#c-shadow)" class="layer-shadow" />

        <!-- Sculpted tilted frosted glass torus / capsule frame -->
        <g class="layer-capsule">
            <rect
                x="230"
                y="265"
                width="340"
                height="390"
                rx="170"
                fill="url(#c-arch)"
                stroke="#ffffff"
                stroke-width="2"
                stroke-opacity="0.9"
                transform="rotate(-14 400 460)"
            />
            <rect
                x="292"
                y="328"
                width="216"
                height="264"
                rx="108"
                fill="#f8f9ff"
                fill-opacity="0.45"
                stroke="#ffffff"
                stroke-width="1.5"
                stroke-opacity="0.75"
                transform="rotate(-14 400 460)"
            />
        </g>

        <!-- Front sweeping frosted ribbon -->
        <g class="layer-ribbon-front">
            <path
                d="M -60 520 C 130 620, 290 360, 500 430 C 660 484, 750 370, 860 320 L 860 385 C 745 438, 650 555, 488 500 C 292 434, 132 688, -60 588 Z"
                fill="url(#c-ribbon-glass)"
                stroke="#ffffff"
                stroke-opacity="0.85"
                stroke-width="1.25"
            />
        </g>

        <!-- Sculpted Iris Hero Sphere -->
        <g class="layer-sphere-iris">
            <circle cx="468" cy="368" r="102" fill="url(#c-sphere-iris)" />
            <ellipse
                cx="436"
                cy="328"
                rx="34"
                ry="18"
                fill="#ffffff"
                fill-opacity="0.55"
                transform="rotate(-28 436 328)"
            />
        </g>

        <!-- Sculpted Berry-Rose Floating Sphere -->
        <g class="layer-sphere-rose">
            <circle cx="290" cy="568" r="68" fill="url(#c-sphere-rose)" />
            <ellipse
                cx="268"
                cy="542"
                rx="22"
                ry="11"
                fill="#ffffff"
                fill-opacity="0.58"
                transform="rotate(-26 268 542)"
            />
        </g>

        <!-- Sculpted Sky Accent Sphere -->
        <g class="layer-sphere-sky">
            <circle cx="535" cy="596" r="42" fill="url(#c-sphere-sky)" />
            <ellipse
                cx="521"
                cy="580"
                rx="13"
                ry="7"
                fill="#ffffff"
                fill-opacity="0.7"
                transform="rotate(-24 521 580)"
            />
        </g>

        <!-- Tiny crisp pearl satellites -->
        <g class="layer-orbit-dot">
            <circle cx="195" cy="340" r="12" fill="#ffffff" fill-opacity="0.95" />
            <circle cx="628" cy="435" r="9" fill="#5e5ce6" fill-opacity="0.85" />
            <circle cx="388" cy="212" r="7" fill="#fb7185" fill-opacity="0.9" />
        </g>
    </svg>

    <!-- Crisp edge frame -->
    <div class="art-frame pointer-events-none absolute inset-0 {compact ? 'rounded-2xl' : 'rounded-[28px]'}"></div>
</div>

<style>
    .art-stage {
        background: linear-gradient(155deg, #f3f2ff 0%, #eef4ff 48%, #fff1f5 100%);
    }

    :global(:root.dark) .art-stage {
        background: linear-gradient(155deg, #131326 0%, #0f172a 52%, #1f1221 100%);
    }

    .art-frame {
        box-shadow:
            inset 0 1px 0 rgb(255 255 255 / 0.85),
            inset 0 0 0 1px rgb(20 20 24 / 0.06);
    }

    :global(:root.dark) .art-frame {
        box-shadow:
            inset 0 1px 0 rgb(255 255 255 / 0.14),
            inset 0 0 0 1px rgb(255 255 255 / 0.08);
    }

    .art-ambient {
        position: absolute;
        border-radius: 9999px;
        filter: blur(56px);
        pointer-events: none;
        will-change: transform;
    }

    .art-ambient-iris {
        top: -8%;
        right: -6%;
        height: 55%;
        width: 58%;
        background: radial-gradient(circle, rgb(129 140 248 / 0.42) 0%, transparent 70%);
        transform: translate3d(calc(var(--px) * -0.4), calc(var(--py) * -0.4), 0);
        animation: drift-ambient-a 16s ease-in-out infinite alternate;
    }

    .art-ambient-rose {
        bottom: -10%;
        left: -8%;
        height: 54%;
        width: 58%;
        background: radial-gradient(circle, rgb(251 113 133 / 0.36) 0%, transparent 70%);
        transform: translate3d(calc(var(--px) * 0.45), calc(var(--py) * 0.45), 0);
        animation: drift-ambient-b 18s ease-in-out infinite alternate;
    }

    .art-ambient-sky {
        bottom: 14%;
        right: 6%;
        height: 40%;
        width: 44%;
        background: radial-gradient(circle, rgb(56 189 248 / 0.34) 0%, transparent 70%);
        transform: translate3d(calc(var(--px) * 0.3), calc(var(--py) * -0.3), 0);
        animation: drift-ambient-a 14s ease-in-out infinite alternate-reverse;
    }

    .layer-ribbon-back {
        transform-origin: 400px 540px;
        transform: translate3d(calc(var(--px) * -0.35), calc(var(--py) * -0.25), 0);
        animation: float-slow 14s ease-in-out infinite alternate;
    }

    .layer-ribbon-front {
        transform-origin: 400px 490px;
        transform: translate3d(calc(var(--px) * 0.4), calc(var(--py) * 0.3), 0);
        animation: float-front 12s ease-in-out infinite alternate;
    }

    .layer-capsule {
        transform-origin: 400px 460px;
        transform: translate3d(calc(var(--px) * 0.25), calc(var(--py) * 0.2), 0);
        animation: tilt-capsule 15s ease-in-out infinite alternate;
    }

    .layer-orbit {
        transform-origin: 400px 470px;
        animation: spin-orbit 38s linear infinite;
    }

    .layer-orbit-dot {
        transform-origin: 400px 460px;
        transform: translate3d(calc(var(--px) * 0.9), calc(var(--py) * 0.8), 0);
        animation: float-sphere-b 9s ease-in-out infinite alternate;
    }

    .layer-sphere-iris {
        transform-origin: 468px 368px;
        transform: translate3d(calc(var(--px) * 0.95), calc(var(--py) * 0.85), 0);
        animation: float-sphere-a 8.5s ease-in-out infinite alternate;
    }

    .layer-sphere-rose {
        transform-origin: 290px 568px;
        transform: translate3d(calc(var(--px) * -0.75), calc(var(--py) * 0.65), 0);
        animation: float-sphere-b 10.5s ease-in-out infinite alternate;
    }

    .layer-sphere-sky {
        transform-origin: 535px 596px;
        transform: translate3d(calc(var(--px) * 1.15), calc(var(--py) * -0.75), 0);
        animation: float-sphere-c 7.5s ease-in-out infinite alternate;
    }

    .layer-shadow {
        transform-origin: 400px 690px;
        animation: breathe-shadow 8.5s ease-in-out infinite alternate;
    }

    @keyframes drift-ambient-a {
        from {
            translate: 0 0;
            scale: 1;
        }
        to {
            translate: -5% 6%;
            scale: 1.08;
        }
    }

    @keyframes drift-ambient-b {
        from {
            translate: 0 0;
            scale: 1.04;
        }
        to {
            translate: 7% -5%;
            scale: 0.95;
        }
    }

    @keyframes float-slow {
        from {
            translate: 0 0;
        }
        to {
            translate: 14px -18px;
        }
    }

    @keyframes float-front {
        from {
            translate: 0 0;
        }
        to {
            translate: -12px 14px;
        }
    }

    @keyframes tilt-capsule {
        from {
            rotate: -1.5deg;
            translate: 0 4px;
        }
        to {
            rotate: 2.5deg;
            translate: 0 -10px;
        }
    }

    @keyframes float-sphere-a {
        from {
            translate: 0 0;
        }
        to {
            translate: -10px -18px;
        }
    }

    @keyframes float-sphere-b {
        from {
            translate: 0 0;
        }
        to {
            translate: 12px -14px;
        }
    }

    @keyframes float-sphere-c {
        from {
            translate: 0 0;
        }
        to {
            translate: -8px 12px;
        }
    }

    @keyframes breathe-shadow {
        from {
            scale: 0.95 1;
            opacity: 0.7;
        }
        to {
            scale: 1.06 1;
            opacity: 1;
        }
    }

    @keyframes spin-orbit {
        from {
            rotate: 0deg;
        }
        to {
            rotate: 360deg;
        }
    }

    @media (prefers-reduced-motion: reduce) {
        .art-ambient-iris,
        .art-ambient-rose,
        .art-ambient-sky,
        .layer-ribbon-back,
        .layer-ribbon-front,
        .layer-capsule,
        .layer-orbit,
        .layer-orbit-dot,
        .layer-sphere-iris,
        .layer-sphere-rose,
        .layer-sphere-sky,
        .layer-shadow {
            animation: none;
        }
    }
</style>
