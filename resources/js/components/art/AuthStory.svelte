<script lang="ts">
    interface StorySlide {
        id: 'connect' | 'avatars' | 'qr';
        title: string;
        description: string;
    }

    interface DemoAvatar {
        id: 'aria' | 'leo' | 'maya';
        name: string;
        mood: string;
        image: string;
        alt: string;
        positionClass: string;
        floatClass: string;
    }

    interface Props {
        compact?: boolean;
        class?: string;
    }

    let { compact = false, class: className = '' }: Props = $props();

    const slides: StorySlide[] = [
        {
            id: 'connect',
            title: 'Chat that feels human',
            description: 'Calm, instant conversations built for close friends and real moments.',
        },
        {
            id: 'avatars',
            title: 'Your avatar, your vibe',
            description: 'Hover any avatar to preview its animation—pick yours during onboarding.',
        },
        {
            id: 'qr',
            title: 'Scan. Add. Say hi.',
            description: 'Share your personal QR card to connect in a second—no phone numbers needed.',
        },
    ];

    const demoAvatars: DemoAvatar[] = [
        {
            id: 'aria',
            name: 'Aria',
            mood: 'Wave',
            image: '/images/avatar-aria.png',
            alt: 'Aria avatar wearing glasses',
            positionClass: 'top-[13%] left-[19%] h-36 w-36 xl:h-40 xl:w-40',
            floatClass: 'avatar-idle-a',
        },
        {
            id: 'leo',
            name: 'Leo',
            mood: 'Bounce',
            image: '/images/avatar-leo.png',
            alt: 'Leo avatar wearing a warm sand beanie',
            positionClass: 'top-[32%] right-[13%] h-36 w-36 xl:h-40 xl:w-40',
            floatClass: 'avatar-idle-b',
        },
        {
            id: 'maya',
            name: 'Maya',
            mood: 'Vibe',
            image: '/images/avatar-maya.png',
            alt: 'Maya avatar wearing green headphones',
            positionClass: 'bottom-[24%] left-[14%] h-32 w-32 xl:h-36 xl:w-36',
            floatClass: 'avatar-idle-c',
        },
    ];

    let activeIndex = $state(0);
    let paused = $state(false);
    let reducedMotion = $state(false);

    // Chat scene choreography step (0..4)
    let chatStep = $state(4);

    // Interactive avatar hover / auto-showcase
    let hoveredAvatar: DemoAvatar['id'] | null = $state(null);
    let spotlightIndex = $state(0);

    // Subtle pointer parallax
    let stageEl: HTMLDivElement | undefined = $state();
    let px = $state(0);
    let py = $state(0);

    const activeSlide = $derived(slides[activeIndex]);
    const activeAvatarId = $derived(hoveredAvatar ?? demoAvatars[spotlightIndex].id);
    const activeAvatar = $derived(demoAvatars.find((avatar) => avatar.id === activeAvatarId) ?? demoAvatars[0]);

    function goTo(index: number) {
        activeIndex = index;
        if (slides[index].id === 'connect') {
            chatStep = 0;
        }
    }

    function handlePointerMove(event: PointerEvent) {
        if (!stageEl || reducedMotion || compact || event.pointerType !== 'mouse') return;
        const rect = stageEl.getBoundingClientRect();
        px = ((event.clientX - rect.left) / rect.width - 0.5) * 18;
        py = ((event.clientY - rect.top) / rect.height - 0.5) * 14;
    }

    function handlePointerLeave() {
        paused = false;
        px = 0;
        py = 0;
    }

    $effect(() => {
        const media = window.matchMedia('(prefers-reduced-motion: reduce)');
        reducedMotion = media.matches;
        const onChange = (event: MediaQueryListEvent) => {
            reducedMotion = event.matches;
        };
        media.addEventListener('change', onChange);
        return () => media.removeEventListener('change', onChange);
    });

    // Auto-cycle story slides calmly
    $effect(() => {
        if (paused || reducedMotion || compact) return;
        const timer = window.setInterval(() => {
            activeIndex = (activeIndex + 1) % slides.length;
        }, 7200);
        return () => window.clearInterval(timer);
    });

    // Drive lively sequential chat conversation loop on Connect slide
    $effect(() => {
        if (activeSlide.id !== 'connect' || compact) return;
        if (reducedMotion) {
            chatStep = 4;
            return;
        }

        chatStep = 0;
        const timers = [
            window.setTimeout(() => (chatStep = 1), 350),
            window.setTimeout(() => (chatStep = 2), 1250),
            window.setTimeout(() => (chatStep = 3), 2450),
            window.setTimeout(() => (chatStep = 4), 3450),
        ];

        return () => timers.forEach((id) => window.clearTimeout(id));
    });

    // Auto-preview each avatar's animation when user isn't hovering
    $effect(() => {
        if (activeSlide.id !== 'avatars' || hoveredAvatar !== null || reducedMotion || compact) return;
        const timer = window.setInterval(() => {
            spotlightIndex = (spotlightIndex + 1) % demoAvatars.length;
        }, 2100);
        return () => window.clearInterval(timer);
    });
</script>

<div
    bind:this={stageEl}
    role="region"
    aria-label="cupcake interactive preview"
    onpointerenter={() => (paused = true)}
    onpointermove={handlePointerMove}
    onpointerleave={handlePointerLeave}
    style:--px="{px.toFixed(1)}px"
    style:--py="{py.toFixed(1)}px"
    class="story-stage relative overflow-hidden select-none {compact ? 'rounded-2xl' : 'rounded-[28px]'} {className}"
>
    <!-- Soft ambient light drifting behind every scene -->
    <div aria-hidden="true" class="ambient-glow ambient-glow-a"></div>
    <div aria-hidden="true" class="ambient-glow ambient-glow-b"></div>

    <!-- SCENE 1: CONNECT & LIVE CHAT -->
    <div
        aria-hidden={activeSlide.id !== 'connect'}
        class="absolute inset-0 transition-[opacity,transform] duration-600 ease-out {activeSlide.id === 'connect'
            ? 'z-10 scale-100 opacity-100'
            : 'pointer-events-none z-0 scale-[1.03] opacity-0'}"
    >
        <img
            src="/images/auth-connect.jpg"
            alt="Two friends smiling and exchanging messages on their phones"
            class="parallax-bg h-full w-full object-cover {compact
                ? 'object-center'
                : 'object-[50%_58%]'} {!reducedMotion && activeSlide.id === 'connect' ? 'bg-breathe' : ''}"
        />

        {#if !compact}
            <!-- Live message arc connecting the two phones -->
            <svg
                viewBox="0 0 600 220"
                aria-hidden="true"
                class="parallax-fg pointer-events-none absolute top-[24%] left-1/2 w-[78%] max-w-[440px] -translate-x-1/2 overflow-visible"
            >
                <path
                    id="cupcake-msg-arc"
                    d="M 110 175 Q 300 45 490 175"
                    fill="none"
                    stroke="#174d3a"
                    stroke-opacity="0.28"
                    stroke-width="2"
                    stroke-dasharray="6 8"
                    class="arc-dash"
                />
                {#if !reducedMotion}
                    <circle r="6" fill="#174d3a">
                        <animateMotion dur="2.6s" repeatCount="indefinite" path="M 110 175 Q 300 45 490 175" />
                    </circle>
                    <circle r="11" fill="#5d9d82" fill-opacity="0.28">
                        <animateMotion dur="2.6s" repeatCount="indefinite" path="M 110 175 Q 300 45 490 175" />
                    </circle>
                    <circle r="4.5" fill="#e3b878">
                        <animateMotion
                            dur="3.2s"
                            begin="1.1s"
                            repeatCount="indefinite"
                            path="M 490 175 Q 300 65 110 175"
                        />
                    </circle>
                {/if}
            </svg>

            <!-- Live sequential chat bubbles right above the characters -->
            <div class="parallax-fg pointer-events-none absolute top-[12%] right-6 left-6 flex flex-col gap-3">
                <!-- Maya typing / Message 1 -->
                <div class="flex items-end gap-2 self-start">
                    <img
                        src="/images/avatar-maya.png"
                        alt=""
                        class="shadow-card h-8 w-8 shrink-0 rounded-full border-2 border-white {chatStep >= 1
                            ? 'opacity-100'
                            : 'opacity-0'} transition-opacity duration-300"
                    />
                    {#if chatStep === 1}
                        <div
                            class="chat-pop shadow-card flex items-center gap-1 rounded-2xl rounded-bl-md bg-white px-4 py-3"
                        >
                            <span class="typing-dot"></span>
                            <span class="typing-dot typing-dot-2"></span>
                            <span class="typing-dot typing-dot-3"></span>
                        </div>
                    {:else if chatStep >= 2}
                        <div
                            class="chat-pop bubble-float-a border-glass-line text-ink shadow-card rounded-2xl rounded-bl-md border bg-white/92 px-4 py-2.5 text-[13.5px] font-medium backdrop-blur-md"
                        >
                            Love your new avatar!
                        </div>
                    {/if}
                </div>

                <!-- Leo typing / Reply -->
                <div class="flex items-end gap-2 self-end">
                    {#if chatStep === 3}
                        <div
                            class="chat-pop bg-primary shadow-card flex items-center gap-1 rounded-2xl rounded-br-md px-4 py-3"
                        >
                            <span class="typing-dot typing-dot-light"></span>
                            <span class="typing-dot typing-dot-2 typing-dot-light"></span>
                            <span class="typing-dot typing-dot-3 typing-dot-light"></span>
                        </div>
                    {:else if chatStep >= 4}
                        <div
                            class="chat-pop bubble-float-b bg-primary text-primary-ink shadow-card relative rounded-2xl rounded-br-md px-4 py-2.5 text-[13.5px] font-medium"
                        >
                            Just picked the wave animation
                            <span
                                aria-hidden="true"
                                class="reaction-pop border-line shadow-card absolute -top-3 -left-2 flex h-6 w-6 items-center justify-center rounded-full border bg-white"
                            >
                                <svg viewBox="0 0 16 16" fill="#e38f40" class="h-3.5 w-3.5">
                                    <path d="M8 13.7s-5-3.1-5-7.2A3 3 0 0 1 8 4.4a3 3 0 0 1 5 2.1c0 4.1-5 7.2-5 7.2Z" />
                                </svg>
                            </span>
                        </div>
                    {/if}
                    <img
                        src="/images/avatar-leo.png"
                        alt=""
                        class="shadow-card h-8 w-8 shrink-0 rounded-full border-2 border-white {chatStep >= 3
                            ? 'opacity-100'
                            : 'opacity-0'} transition-opacity duration-300"
                    />
                </div>
            </div>
        {/if}
    </div>

    <!-- SCENE 2: INTERACTIVE HOVER-ANIMATED AVATARS -->
    <div
        aria-hidden={activeSlide.id !== 'avatars'}
        class="avatars-stage absolute inset-0 transition-[opacity,transform] duration-600 ease-out {activeSlide.id ===
        'avatars'
            ? 'z-10 scale-100 opacity-100'
            : 'pointer-events-none z-0 scale-[1.03] opacity-0'}"
    >
        {#if compact}
            <img
                src="/images/auth-avatars.jpg"
                alt="Three expressive custom character avatars"
                class="h-full w-full object-cover object-center"
            />
        {:else}
            <!-- Subtle decorative floating sparkles -->
            <svg
                viewBox="0 0 600 720"
                aria-hidden="true"
                class="parallax-bg pointer-events-none absolute inset-0 h-full w-full"
            >
                <circle
                    cx="300"
                    cy="300"
                    r="190"
                    fill="none"
                    stroke="#174d3a"
                    stroke-opacity="0.1"
                    stroke-width="1.4"
                    stroke-dasharray="8 12"
                    class="slow-spin"
                />
                <path d="M465 130l6 14 14 6-14 6-6 14-6-14-14-6 14-6z" fill="#e3b878" class="sparkle-pulse" />
                <path
                    d="M120 270l5 11 11 5-11 5-5 11-5-11-11-5 11-5z"
                    fill="#5d9d82"
                    class="sparkle-pulse sparkle-delay"
                />
                <path d="M430 485l4 10 10 4-10 4-4 10-4-10-10-4 10-4z" fill="#ffffff" class="sparkle-pulse" />
                <circle cx="155" cy="145" r="5" fill="#174d3a" fill-opacity="0.45" class="dot-float" />
                <circle cx="505" cy="245" r="6" fill="#ffffff" class="dot-float" />
            </svg>

            <!-- Three real independently animated avatar buttons -->
            {#each demoAvatars as avatar (avatar.id)}
                <button
                    type="button"
                    onpointerenter={() => (hoveredAvatar = avatar.id)}
                    onpointerleave={() => (hoveredAvatar = null)}
                    onfocus={() => (hoveredAvatar = avatar.id)}
                    onblur={() => (hoveredAvatar = null)}
                    onclick={() => (hoveredAvatar = avatar.id)}
                    aria-label="Preview {avatar.name} {avatar.mood} animation"
                    class="parallax-fg group focus-visible:outline-accent absolute cursor-pointer rounded-full focus-visible:outline-2 focus-visible:outline-offset-4 {avatar.positionClass}"
                >
                    <!-- Expanding aura pulse when active/hovered -->
                    {#if activeAvatarId === avatar.id}
                        <span
                            aria-hidden="true"
                            class="aura-pulse border-primary/45 pointer-events-none absolute -inset-2 rounded-full border-2"
                        ></span>
                    {/if}

                    <div
                        class="relative h-full w-full rounded-full p-1 transition-[transform,box-shadow] duration-300 {activeAvatarId ===
                        avatar.id
                            ? avatar.id === 'aria'
                                ? 'shadow-elevated anim-aria bg-white'
                                : avatar.id === 'leo'
                                  ? 'shadow-elevated anim-leo bg-white'
                                  : 'shadow-elevated anim-maya bg-white'
                            : 'shadow-card bg-white/90 ' + avatar.floatClass}"
                    >
                        <img src={avatar.image} alt={avatar.alt} class="h-full w-full rounded-full object-cover" />
                    </div>

                    <!-- Mood pill under active avatar -->
                    <span
                        class="shadow-card pointer-events-none absolute -bottom-3 left-1/2 inline-flex -translate-x-1/2 items-center gap-1.5 rounded-full border px-3 py-1 text-[12px] font-medium whitespace-nowrap transition-all duration-250 {activeAvatarId ===
                        avatar.id
                            ? 'border-primary bg-primary text-primary-ink scale-100 opacity-100'
                            : 'border-line text-ink scale-90 bg-white/95 opacity-0 group-hover:scale-100 group-hover:opacity-100'}"
                    >
                        {#if avatar.id === 'maya'}
                            <span class="eq-bars inline-flex h-2.5 items-end gap-[2px]" aria-hidden="true">
                                <span class="eq-bar eq-bar-1"></span>
                                <span class="eq-bar eq-bar-2"></span>
                                <span class="eq-bar eq-bar-3"></span>
                            </span>
                        {:else}
                            <span
                                class="h-1.5 w-1.5 rounded-full {avatar.id === 'leo' ? 'bg-sand' : 'bg-white'}"
                                aria-hidden="true"
                            ></span>
                        {/if}
                        {avatar.name} · {avatar.mood}
                    </span>
                </button>
            {/each}

            <!-- Live interactive hint badge at top -->
            <div class="pointer-events-none absolute top-6 right-6 left-6 z-20 flex items-center justify-between">
                <span
                    class="border-glass-line bg-glass text-ink shadow-card inline-flex items-center gap-2 rounded-full border px-3.5 py-1.5 text-[12.5px] font-medium backdrop-blur-xl"
                >
                    <span class="live-dot bg-primary h-2 w-2 rounded-full"></span>
                    Live preview · {activeAvatar.name} ({activeAvatar.mood})
                </span>
            </div>
        {/if}
    </div>

    <!-- SCENE 3: QR CODE SCAN -->
    <div
        aria-hidden={activeSlide.id !== 'qr'}
        class="absolute inset-0 transition-[opacity,transform] duration-600 ease-out {activeSlide.id === 'qr'
            ? 'z-10 scale-100 opacity-100'
            : 'pointer-events-none z-0 scale-[1.03] opacity-0'}"
    >
        <img
            src="/images/auth-qr.jpg"
            alt="Two people connecting effortlessly by scanning a QR code"
            class="parallax-bg h-full w-full object-cover {compact
                ? 'object-center'
                : 'object-[50%_54%]'} {!reducedMotion && activeSlide.id === 'qr' ? 'bg-breathe' : ''}"
        />

        {#if !compact}
            <!-- Floating live QR scanner badge with sweeping laser line -->
            <div
                class="parallax-fg pointer-events-none absolute top-7 right-6 left-6 z-20 flex flex-col items-center gap-3"
            >
                <div
                    class="border-glass-line bg-glass shadow-elevated relative flex items-center gap-3.5 rounded-2xl border px-4 py-3 backdrop-blur-xl"
                >
                    <!-- Expanding pulse rings -->
                    <span aria-hidden="true" class="qr-ring qr-ring-1"></span>
                    <span aria-hidden="true" class="qr-ring qr-ring-2"></span>

                    <!-- Crisp mini QR frame with animated laser beam -->
                    <div
                        class="border-primary/25 relative h-12 w-12 shrink-0 overflow-hidden rounded-xl border bg-white p-1.5"
                    >
                        <svg viewBox="0 0 24 24" fill="#174d3a" aria-hidden="true" class="h-full w-full">
                            <rect
                                x="2"
                                y="2"
                                width="7"
                                height="7"
                                rx="1.5"
                                fill="none"
                                stroke="#174d3a"
                                stroke-width="2"
                            />
                            <rect x="4.5" y="4.5" width="2" height="2" />
                            <rect
                                x="15"
                                y="2"
                                width="7"
                                height="7"
                                rx="1.5"
                                fill="none"
                                stroke="#174d3a"
                                stroke-width="2"
                            />
                            <rect x="17.5" y="4.5" width="2" height="2" />
                            <rect
                                x="2"
                                y="15"
                                width="7"
                                height="7"
                                rx="1.5"
                                fill="none"
                                stroke="#174d3a"
                                stroke-width="2"
                            />
                            <rect x="4.5" y="17.5" width="2" height="2" />
                            <rect x="12" y="11" width="2.5" height="2.5" rx="0.5" />
                            <rect x="16" y="12" width="2.5" height="2.5" rx="0.5" />
                            <rect x="12" y="15.5" width="2.5" height="2.5" rx="0.5" />
                            <rect x="19" y="15.5" width="2.5" height="2.5" rx="0.5" />
                            <rect x="15.5" y="19" width="2.5" height="2.5" rx="0.5" />
                        </svg>
                        <div class="qr-laser"></div>
                    </div>

                    <div class="pr-1">
                        <p class="text-ink flex items-center gap-1.5 text-[13.5px] font-semibold">
                            <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class="text-success h-4 w-4">
                                <circle cx="8" cy="8" r="6.5" stroke="currentColor" stroke-width="1.6" />
                                <path
                                    d="M5.2 8.2L7 10L10.8 6.2"
                                    stroke="currentColor"
                                    stroke-width="1.7"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    class="check-draw"
                                />
                            </svg>
                            Connected instantly
                        </p>
                        <p class="text-ink-muted text-[12px]">Scan a friend's cupcake card</p>
                    </div>
                </div>
            </div>
        {/if}
    </div>

    {#if !compact}
        <!-- Frosted glass story caption + interactive slide controls -->
        <div class="absolute right-5 bottom-5 left-5 z-20">
            <div class="border-glass-line bg-glass rounded-2xl border px-5 py-4 backdrop-blur-xl">
                <p class="text-ink text-[16px] font-semibold tracking-[-0.015em]">
                    {activeSlide.title}
                </p>
                <p class="text-ink-muted mt-1 text-[13.5px] leading-snug">
                    {activeSlide.description}
                </p>

                <div class="mt-4 flex items-center gap-2" role="tablist" aria-label="Story slides">
                    {#each slides as slide, index (slide.id)}
                        <button
                            type="button"
                            role="tab"
                            aria-selected={activeIndex === index}
                            aria-label="Show {slide.title}"
                            onclick={() => goTo(index)}
                            class="focus-visible:outline-accent h-1.5 cursor-pointer overflow-hidden rounded-full transition-all duration-300 focus-visible:outline-2 focus-visible:outline-offset-2 {activeIndex ===
                            index
                                ? 'bg-primary/20 w-10'
                                : 'bg-ink/15 hover:bg-ink/30 w-5'}"
                        >
                            {#if activeIndex === index}
                                <span
                                    class="bg-primary block h-full rounded-full {paused || reducedMotion
                                        ? 'w-full'
                                        : 'story-progress'}"
                                ></span>
                            {/if}
                        </button>
                    {/each}
                </div>
            </div>
        </div>
    {/if}

    <div class="story-frame pointer-events-none absolute inset-0 {compact ? 'rounded-2xl' : 'rounded-[28px]'}"></div>
</div>

<style>
    .story-stage {
        background-color: #ebf1ec;
    }

    .avatars-stage {
        background: linear-gradient(155deg, #e5eee7 0%, #edf2ee 50%, #f4efe4 100%);
    }

    .story-frame {
        box-shadow: inset 0 0 0 1px rgb(18 24 20 / 0.06);
    }

    /* Ambient light */
    .ambient-glow {
        position: absolute;
        z-index: 1;
        border-radius: 9999px;
        filter: blur(60px);
        pointer-events: none;
    }

    .ambient-glow-a {
        top: -8%;
        right: -6%;
        height: 45%;
        width: 48%;
        background: radial-gradient(circle, rgb(93 157 130 / 0.25) 0%, transparent 72%);
        animation: glow-drift 12s ease-in-out infinite alternate;
    }

    .ambient-glow-b {
        bottom: 6%;
        left: -6%;
        height: 40%;
        width: 45%;
        background: radial-gradient(circle, rgb(227 184 120 / 0.28) 0%, transparent 72%);
        animation: glow-drift 15s ease-in-out infinite alternate-reverse;
    }

    /* Smooth mouse parallax layers */
    .parallax-bg {
        transform: translate3d(calc(var(--px) * -0.45), calc(var(--py) * -0.45), 0);
        transition: transform 0.35s cubic-bezier(0.22, 1, 0.36, 1);
    }

    .parallax-fg {
        transform: translate3d(calc(var(--px) * 0.65), calc(var(--py) * 0.65), 0);
        transition: transform 0.35s cubic-bezier(0.22, 1, 0.36, 1);
    }

    .bg-breathe {
        animation: bg-breathe 8s ease-in-out infinite alternate;
    }

    /* Chat scene animations */
    .arc-dash {
        animation: dash-move 2.2s linear infinite;
    }

    .chat-pop {
        animation: chat-pop 0.45s cubic-bezier(0.34, 1.56, 0.64, 1) both;
    }

    .bubble-float-a {
        animation:
            chat-pop 0.45s cubic-bezier(0.34, 1.56, 0.64, 1) both,
            bubble-bob 3.6s ease-in-out 0.45s infinite alternate;
    }

    .bubble-float-b {
        animation:
            chat-pop 0.45s cubic-bezier(0.34, 1.56, 0.64, 1) both,
            bubble-bob 4.1s ease-in-out 0.5s infinite alternate-reverse;
    }

    .reaction-pop {
        animation:
            chat-pop 0.5s cubic-bezier(0.34, 1.8, 0.64, 1) 0.25s both,
            heart-beat 2.2s ease-in-out 0.8s infinite;
    }

    .typing-dot {
        height: 6px;
        width: 6px;
        border-radius: 9999px;
        background-color: #174d3a;
        animation: typing-bounce 1s ease-in-out infinite;
    }

    .typing-dot-light {
        background-color: #ffffff;
    }

    .typing-dot-2 {
        animation-delay: 0.16s;
    }

    .typing-dot-3 {
        animation-delay: 0.32s;
    }

    /* Avatar scene animations */
    .avatar-idle-a {
        animation: float-idle 4.2s ease-in-out infinite alternate;
    }

    .avatar-idle-b {
        animation: float-idle 4.8s ease-in-out 0.6s infinite alternate-reverse;
    }

    .avatar-idle-c {
        animation: float-idle 3.9s ease-in-out 0.3s infinite alternate;
    }

    .anim-aria {
        animation: avatar-wave 0.9s ease-in-out infinite;
    }

    .anim-leo {
        animation: avatar-bounce 0.72s cubic-bezier(0.34, 1.56, 0.64, 1) infinite;
    }

    .anim-maya {
        animation: avatar-vibe 1s ease-in-out infinite;
    }

    .aura-pulse {
        animation: aura-pulse 1.5s ease-out infinite;
    }

    .live-dot {
        animation: live-blink 1.6s ease-in-out infinite;
    }

    .eq-bar {
        display: block;
        width: 2.5px;
        border-radius: 9999px;
        background-color: #6ec49c;
        animation: eq-bounce 0.7s ease-in-out infinite alternate;
    }

    .eq-bar-1 {
        height: 6px;
    }

    .eq-bar-2 {
        height: 10px;
        animation-delay: 0.2s;
    }

    .eq-bar-3 {
        height: 7px;
        animation-delay: 0.38s;
    }

    .slow-spin {
        transform-origin: 300px 300px;
        animation: spin-slow 48s linear infinite;
    }

    .sparkle-pulse {
        transform-box: fill-box;
        transform-origin: center;
        animation: sparkle 2.8s ease-in-out infinite;
    }

    .sparkle-delay {
        animation-delay: 1.1s;
    }

    .dot-float {
        animation: float-idle 3.5s ease-in-out infinite alternate;
    }

    /* QR scene animations */
    .qr-laser {
        position: absolute;
        left: 4px;
        right: 4px;
        height: 2px;
        border-radius: 9999px;
        background: linear-gradient(90deg, transparent, #174d3a, #5d9d82, transparent);
        box-shadow: 0 0 8px rgb(23 77 58 / 0.55);
        animation: laser-scan 2s ease-in-out infinite;
    }

    .qr-ring {
        position: absolute;
        left: 22px;
        top: 50%;
        width: 48px;
        height: 48px;
        margin-top: -24px;
        border-radius: 14px;
        border: 1.5px solid rgb(23 77 58 / 0.45);
        pointer-events: none;
        animation: qr-pulse 2.4s ease-out infinite;
    }

    .qr-ring-2 {
        animation-delay: 1.2s;
    }

    .check-draw {
        stroke-dasharray: 12;
        stroke-dashoffset: 0;
        animation: check-loop 2.4s ease-in-out infinite;
    }

    /* Story progress bar */
    .story-progress {
        width: 100%;
        transform-origin: left center;
        animation: fill-progress 7.2s linear both;
    }

    @keyframes glow-drift {
        from {
            translate: 0 0;
            scale: 1;
        }
        to {
            translate: -6% 8%;
            scale: 1.12;
        }
    }

    @keyframes bg-breathe {
        from {
            scale: 1;
        }
        to {
            scale: 1.03;
        }
    }

    @keyframes dash-move {
        to {
            stroke-dashoffset: -28;
        }
    }

    @keyframes chat-pop {
        from {
            opacity: 0;
            transform: translateY(12px) scale(0.88);
        }
        to {
            opacity: 1;
            transform: translateY(0) scale(1);
        }
    }

    @keyframes bubble-bob {
        from {
            translate: 0 0;
        }
        to {
            translate: 0 -6px;
        }
    }

    @keyframes heart-beat {
        0%,
        100% {
            transform: scale(1);
        }
        20% {
            transform: scale(1.18);
        }
        40% {
            transform: scale(1);
        }
    }

    @keyframes typing-bounce {
        0%,
        100% {
            transform: translateY(0);
            opacity: 0.45;
        }
        50% {
            transform: translateY(-4px);
            opacity: 1;
        }
    }

    @keyframes float-idle {
        from {
            translate: 0 0;
        }
        to {
            translate: 0 -10px;
        }
    }

    @keyframes avatar-wave {
        0%,
        100% {
            transform: rotate(-6deg) translateY(-4px) scale(1.06);
        }
        50% {
            transform: rotate(7deg) translateY(-8px) scale(1.08);
        }
    }

    @keyframes avatar-bounce {
        0%,
        100% {
            transform: translateY(0) scale(1.07, 1.02);
        }
        45% {
            transform: translateY(-16px) scale(1.04, 1.09);
        }
    }

    @keyframes avatar-vibe {
        0%,
        100% {
            transform: translateX(-4px) rotate(-3deg) scale(1.06);
        }
        50% {
            transform: translateX(4px) rotate(3deg) scale(1.08);
        }
    }

    @keyframes aura-pulse {
        0% {
            transform: scale(0.96);
            opacity: 0.7;
        }
        100% {
            transform: scale(1.18);
            opacity: 0;
        }
    }

    @keyframes live-blink {
        0%,
        100% {
            opacity: 1;
            transform: scale(1);
        }
        50% {
            opacity: 0.4;
            transform: scale(0.8);
        }
    }

    @keyframes eq-bounce {
        from {
            transform: scaleY(0.45);
        }
        to {
            transform: scaleY(1);
        }
    }

    @keyframes spin-slow {
        to {
            transform: rotate(360deg);
        }
    }

    @keyframes sparkle {
        0%,
        100% {
            transform: scale(0.8) rotate(0deg);
            opacity: 0.55;
        }
        50% {
            transform: scale(1.2) rotate(18deg);
            opacity: 1;
        }
    }

    @keyframes laser-scan {
        0%,
        100% {
            top: 6px;
        }
        50% {
            top: calc(100% - 8px);
        }
    }

    @keyframes qr-pulse {
        0% {
            transform: scale(1);
            opacity: 0.6;
        }
        100% {
            transform: scale(1.5);
            opacity: 0;
        }
    }

    @keyframes check-loop {
        0% {
            stroke-dashoffset: 12;
        }
        35%,
        85% {
            stroke-dashoffset: 0;
        }
        100% {
            stroke-dashoffset: 0;
        }
    }

    @keyframes fill-progress {
        from {
            transform: scaleX(0);
        }
        to {
            transform: scaleX(1);
        }
    }

    @media (prefers-reduced-motion: reduce) {
        .ambient-glow-a,
        .ambient-glow-b,
        .bg-breathe,
        .arc-dash,
        .chat-pop,
        .bubble-float-a,
        .bubble-float-b,
        .reaction-pop,
        .typing-dot,
        .avatar-idle-a,
        .avatar-idle-b,
        .avatar-idle-c,
        .anim-aria,
        .anim-leo,
        .anim-maya,
        .aura-pulse,
        .live-dot,
        .eq-bar,
        .slow-spin,
        .sparkle-pulse,
        .dot-float,
        .qr-laser,
        .qr-ring,
        .check-draw,
        .story-progress {
            animation: none;
        }
    }
</style>
