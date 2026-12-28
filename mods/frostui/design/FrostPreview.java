import com.google.gson.Gson;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.LogoRenderer;
import net.minecraft.client.gui.components.SplashRenderer;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;

/** Display-only title screen, compiled against the user's installed Java client. */
public final class FrostPreview {
    private record Layer(String id, int x, int y, int w, int h, String label, int text, int color, float size,
            boolean button, boolean hover, boolean logo, boolean splash, boolean motion, boolean random,
            int art) {
        boolean valid() {
            return id != null && id.length() <= 40 && label != null && label.length() <= 256 && x >= 0
                    && y >= 0 && w >= 8 && h >= 8 && x <= 480 - w && y <= 270 - h && art >= 0 && art <= 4
                    && size >= 0.5f && size <= 4;
        }
    }
    private record Layout(boolean panorama, int background, boolean video, boolean landscape, Layer[] items) {
    }

    // Slots are fixed paths written atomically by the local server. Only user
    // media and Frost's own landscape are uploaded to the game's renderer.
    private static final class Media {
        final Path path;
        final Identifier id;
        final int width, height;
        DynamicTexture texture;
        java.nio.file.attribute.FileTime stamp;
        java.nio.IntBuffer frames;
        int previous = -1;

        Media(String name, int width, int height) {
            path = file.resolveSibling(name);
            id = Identifier.fromNamespaceAndPath("frostui", name);
            this.width = width;
            this.height = height;
        }

        void paint(GuiGraphicsExtractor draw, int x, int y, int w, int h) {
            try {
                if (!Files.exists(path))
                    return;
                var modified = Files.getLastModifiedTime(path);
                if (!modified.equals(stamp)) {
                    byte[] data = Files.readAllBytes(path);
                    if (data.length == 0 || data.length % (width * height * 4) != 0)
                        return;
                    frames = ByteBuffer.wrap(data).order(ByteOrder.LITTLE_ENDIAN).asIntBuffer();
                    stamp = modified;
                    previous = -1;
                }
            } catch (java.io.IOException ignored) {
                return;
            }
            if (texture == null) {
                texture = new DynamicTexture(id::toString, width, height, false);
                Minecraft.getInstance().getTextureManager().register(id, texture);
            }
            int index = Math.floorMod(System.nanoTime() / 83_333_333L, frames.capacity() / (width * height));
            if (index != previous) {
                int offset = index * width * height;
                var pixels = texture.getPixels();
                for (int row = 0; row < height; row++)
                    for (int col = 0; col < width; col++) pixels.setPixelABGR(col, row, frames.get(offset++));
                texture.upload();
                previous = index;
            }
            draw.blit(RenderPipelines.GUI_TEXTURED, id, x, y, 0, 0, w, h, width, height, width, height);
        }
    }
    private static volatile Layout layout;
    private static final Path file = Path.of(System.getenv("FROST_LAYOUT"));

    private static final Path idle = file.resolveSibling("layout.idle");

    public static void main(String[] args) {
        Thread.ofPlatform().daemon().start(FrostPreview::watch);
        net.minecraft.client.main.Main.main(args);
    }

    private static void watch() {
        Gson gson = new Gson();
        String previous = "";
        try {
            Thread.sleep(2500);
            boolean attached = false;
            while (true) {
                Thread.sleep(40);
                String next = Files.readString(file);
                if (!next.equals(previous)) {
                    previous = next;
                    try {
                        Layout candidate = gson.fromJson(next, Layout.class);
                        if (candidate != null && candidate.items != null && candidate.items.length <= 32
                                && java.util.Arrays.stream(candidate.items)
                                        .allMatch(l -> l != null && l.valid()))
                            layout = candidate;
                    } catch (RuntimeException ignored) {
                        // An incomplete edit must not interrupt the render loop.
                    }
                }
                if (!attached) {
                    Minecraft mc = Minecraft.getInstance();
                    if (mc == null || mc.gui == null)
                        continue;
                    attached =
                            mc.submit(() -> {
                                  if (mc.gui.overlay() != null || !(mc.gui.screen() instanceof TitleScreen))
                                      return false;
                                  mc.gui.setScreen(new Preview());
                                  return true;
                              }).join();
                }
            }
        } catch (Exception e) {
            e.printStackTrace();
        }
    }

    private static final class Preview extends TitleScreen {
        private final Map<String, AbstractWidget> controls = new HashMap<>();
        private final Media[] images = java.util.stream.IntStream.range(0, 4)
                                               .mapToObj(i -> new Media("image" + i, 256, 256))
                                               .toArray(Media[] ::new);
        private final Media video = new Media("video", 320, 180);
        private final Identifier range = Identifier.fromNamespaceAndPath("frostui", "landscape");
        private SplashRenderer splash;
        private boolean ready;

        @Override
        protected void init() {
            super.init();
            controls.clear();
            try (var in = Files.newInputStream(file.resolveSibling("range.png"))) {
                var image = com.mojang.blaze3d.platform.NativeImage.read(in);
                Minecraft.getInstance().getTextureManager().register(
                        range, new DynamicTexture(range::toString, image));
            } catch (java.io.IOException e) {
                throw new IllegalStateException(e);
            }
            splash = Minecraft.getInstance().gui.splashManager().getSplash();
            // The preview window is locked to 480 x 270 GUI units (scale 3).
            for (var child : children()) {
                if (!(child instanceof AbstractWidget button))
                    continue;
                String name = switch (button.getX() + "," + button.getY()) {
                    case "140,115" -> "worlds";
                    case "140,139" -> "servers";
                    case "140,163" -> "realms";
                    case "206,187" -> "friends";
                    case "230,187" -> "language";
                    case "254,187" -> "accessibility";
                    case "140,211" -> "options";
                    case "242,211" -> "quit";
                    default -> "";
                };
                if (!name.isEmpty())
                    controls.put(name, button);
            }
            System.out.println("Frost UI controls: " + controls.keySet());
        }

        @Override
        public void extractRenderState(GuiGraphicsExtractor draw, int mx, int my, float tick) {
            // Throttle the isolated software renderer when nobody is viewing the title.
            if (Files.exists(idle))
                java.util.concurrent.locks.LockSupport.parkNanos(300_000_000L);
            Layout scene = layout;
            if (scene == null) {
                super.extractRenderState(draw, -1, -1, tick);
            } else {
                if (scene.panorama)
                    extractPanorama(draw, tick);
                else {
                    draw.fill(0, 0, width, height, scene.background | 0xff000000);
                    if (scene.video)
                        video.paint(draw, 0, 0, width, height);
                    else if (scene.landscape)
                        draw.blit(RenderPipelines.GUI_TEXTURED, range, 0, 0, 0, 0, width, height, width,
                                height);
                }
                for (Layer l : scene.items) paint(draw, l, tick);
            }
            if (!ready) {
                try {
                    Files.createFile(Path.of(file + ".ready"));
                    ready = true;
                } catch (java.io.IOException e) {
                    throw new IllegalStateException(e);
                }
            }
        }

        private void paint(GuiGraphicsExtractor draw, Layer l, float tick) {
            var pose = draw.pose();
            if (l.art > 0) {
                images[l.art - 1].paint(draw, l.x, l.y, l.w, l.h);
                return;
            }
            if (l.logo) {
                boolean main = l.id.equals("heading");
                draw.blit(RenderPipelines.GUI_TEXTURED,
                        main ? LogoRenderer.MINECRAFT_LOGO : LogoRenderer.MINECRAFT_EDITION, l.x, l.y, 0, 0,
                        l.w, l.h, main ? 256 : 128, main ? 44 : 14, main ? 256 : 128, main ? 64 : 16);
                return;
            }
            if (l.splash && (l.random || (l.motion && l.text == 0xffffff55 && l.size == 1.4f))) {
                SplashRenderer renderer = l.random ? splash : new SplashRenderer(Component.literal(l.label));
                if (renderer != null) {
                    pose.pushMatrix();
                    pose.translate(l.x + l.w / 2f, l.y + l.h / 2f)
                            .scale(l.w / 150f, l.h / 34f)
                            .translate(-365, -64);
                    renderer.extractRenderState(draw, 480, font, 1f);
                    pose.popMatrix();
                }
                return;
            }
            if (l.button && l.color == 0xff808080) {
                AbstractWidget button = controls.get(l.id);
                if (button == null
                        || (!l.label.isEmpty()
                                && java.util.Set.of("friends", "language", "accessibility").contains(l.id)))
                    button = Button.builder(Component.empty(), b -> {}).build();
                button.setX(l.x);
                button.setY(l.y);
                button.setSize(l.w, l.h);
                button.setAlpha(1f);
                button.setFocused(false);
                boolean normal = l.size == 1 && l.text == -1;
                button.setMessage(Component.literal(normal ? l.label : ""));
                button.extractRenderState(draw, l.hover ? l.x + 1 : -1, l.hover ? l.y + 1 : -1, tick);
                if (normal)
                    return;
            } else if ((l.color >>> 24) != 0) {
                draw.fill(l.x, l.y, l.x + l.w, l.y + l.h, l.color);
            }
            if (l.label.isEmpty())
                return;
            int length = font.width(l.label);
            float scale = Math.min(l.size, Math.min(l.h / 9f, l.w / (float) Math.max(1, length)));
            pose.pushMatrix();
            pose.translate(l.x + l.w / 2f, l.y + l.h / 2);
            if (l.splash) {
                pose.rotate((float) Math.toRadians(-16));
                if (l.motion)
                    scale *= 1f + .035f * (float) Math.sin(System.currentTimeMillis() * .00628);
            }
            float offset = switch (l.id) {
                case "version" -> -l.w / 2f;
                case "copyright" -> l.w / 2f - length* scale;
                default -> -length* scale / 2;
            };
            pose.translate(offset, -4f * scale).scale(scale, scale);
            draw.text(font, l.label, 0, 0, l.text, true);
            pose.popMatrix();
        }
    }
}
