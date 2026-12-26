<script lang="ts">
    interface StorySlide {
        id: 'connect' | 'avatars' | 'qr';
        image: string;
        alt: string;
        title: string;
        description: string;
    }

    interface Props {
        compact?: boolean;
        class?: string;
    }

    let { compact = false, class: className = '' }: Props = $props();

    const slides: StorySlide[] = [
        {
            id: 'connect',
            image: '/images/auth-connect.jpg',
            alt: 'Two friends smiling and exchanging messages on their phones',
            title: 'Chat that feels human',
            description: 'Calm, instant conversations built for close friends and real moments.',
        },
        {
            id: 'avatars',
            image: '/images/auth-avatars.jpg',
            alt: 'Three expressive custom character avatars',
            title: 'Your avatar, your vibe',
            description: 'Create your own 3D avatar and pick animations that play on hover.',
        },
        {
            id: 'qr',
            image: '/images/auth-qr.jpg',
            alt: 'Two people connecting effortlessly by scanning a QR code',
            title: 'Scan. Add. Say hi.',
            description: 'Share your personal QR card to connect in a second—no phone numbers needed.',
        },
    ];

    let activeIndex = $state(0);
    let paused = $state(false);
    let reducedMotion = $state(false);

    const activeSlide = $derived(slides[activeIndex]);

    function goTo(index: number) {
        activeIndex = index;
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

    $effect(() => {
        if (paused || reducedMotion || compact) return;

        const timer = window.setInterval(() => {
            activeIndex = (activeIndex + 1) % slides.length;
        }, 5500);

        return () => window.clearInterval(timer);
    });
</script>

<div
    role="region"
    aria-label="cupcake feature highlights"
    onpointerenter={() => (paused = true)}
    onpointerleave={() => (paused = false)}
    class="story-stage relative overflow-hidden select-none {compact ? 'rounded-2xl' : 'rounded-[28px]'} {className}"
>
    <!-- Soft layered illustration slides -->
    {#each slides as slide, index (slide.id)}
        <div
            aria-hidden={activeIndex !== index}
            class="absolute inset-0 flex items-center justify-center transition-[opacity,transform] duration-700 ease-out {activeIndex ===
            index
                ? 'z-10 scale-100 opacity-100'
                : 'pointer-events-none z-0 scale-[1.03] opacity-0'}"
        >
            <img
                src={slide.image}
                alt={slide.alt}
                class="story-img h-full w-full object-cover {compact
                    ? 'object-center'
                    : 'object-[50%_38%]'} {activeIndex === index && !reducedMotion ? 'story-float' : ''}"
            />
        </div>
    {/each}

    {#if !compact}
        <!-- Floating animated story micro-overlays -->
        {#if activeSlide.id === 'connect'}
            <div class="pointer-events-none absolute top-7 right-7 left-7 z-20 flex flex-col gap-2.5">
                <div
                    class="story-bubble story-bubble-1 border-glass-line bg-glass shadow-card text-ink max-w-[240px] self-start rounded-2xl rounded-bl-md border px-3.5 py-2.5 text-[13px] font-medium backdrop-blur-xl"
                >
                    Love the new avatar look!
                </div>
                <div
                    class="story-bubble story-bubble-2 bg-primary text-primary-ink shadow-card max-w-[220px] self-end rounded-2xl rounded-br-md px-3.5 py-2.5 text-[13px] font-medium"
                >
                    Just picked the wave animation
                </div>
            </div>
        {:else if activeSlide.id === 'avatars'}
            <div class="pointer-events-none absolute top-7 right-7 left-7 z-20 flex justify-end">
                <span
                    class="story-bubble story-bubble-1 border-glass-line bg-glass text-ink shadow-card inline-flex items-center gap-2 rounded-full border px-3.5 py-2 text-[12.5px] font-medium backdrop-blur-xl"
                >
                    <span class="bg-accent h-2 w-2 rounded-full"></span>
                    Hover to animate
                </span>
            </div>
        {:else}
            <div class="pointer-events-none absolute top-7 right-7 left-7 z-20 flex justify-center">
                <span
                    class="story-bubble story-bubble-1 border-glass-line bg-glass text-ink shadow-card inline-flex items-center gap-2 rounded-full border px-3.5 py-2 text-[12.5px] font-medium backdrop-blur-xl"
                >
                    <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class="text-success h-3.5 w-3.5">
                        <circle cx="8" cy="8" r="6.5" stroke="currentColor" stroke-width="1.6" />
                        <path
                            d="M5.4 8.2L7.1 9.9L10.6 6.4"
                            stroke="currentColor"
                            stroke-width="1.6"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        />
                    </svg>
                    Connected instantly
                </span>
            </div>
        {/if}

        <!-- Frosted glass story caption + interactive slide controls -->
        <div class="absolute right-5 bottom-5 left-5 z-20">
            <div class="border-glass-line bg-glass rounded-2xl border px-5 py-4 backdrop-blur-xl">
                <div class="flex items-start justify-between gap-4">
                    <div class="min-w-0">
                        <p class="text-ink text-[16px] font-semibold tracking-[-0.015em]">
                            {activeSlide.title}
                        </p>
                        <p class="text-ink-muted mt-1 text-[13.5px] leading-snug">
                            {activeSlide.description}
                        </p>
                    </div>
                </div>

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
        background-color: #edf2ee;
    }

    .story-frame {
        box-shadow: inset 0 0 0 1px rgb(18 24 20 / 0.06);
    }

    .story-float {
        animation: gentle-float 6.5s ease-in-out infinite alternate;
        will-change: transform;
    }

    .story-bubble {
        animation: bubble-in 0.55s cubic-bezier(0.22, 1, 0.36, 1) both;
    }

    .story-bubble-2 {
        animation-delay: 0.25s;
    }

    .story-progress {
        width: 100%;
        transform-origin: left center;
        animation: fill-progress 5.5s linear both;
    }

    @keyframes gentle-float {
        from {
            transform: translateY(0) scale(1);
        }
        to {
            transform: translateY(-6px) scale(1.015);
        }
    }

    @keyframes bubble-in {
        from {
            opacity: 0;
            transform: translateY(10px) scale(0.96);
        }
        to {
            opacity: 1;
            transform: translateY(0) scale(1);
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
        .story-float,
        .story-bubble,
        .story-progress {
            animation: none;
        }
    }
</style>
