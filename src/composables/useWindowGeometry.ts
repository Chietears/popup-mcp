import { invoke } from "@tauri-apps/api/core";
import {
  getCurrentWindow,
  LogicalPosition,
  LogicalSize,
} from "@tauri-apps/api/window";

interface SizeLike {
  width: number;
  height: number;
}

interface PositionLike {
  x: number;
  y: number;
}

export function useWindowGeometry(layout: string, fallbackSize: SizeLike) {
  const appWindow = getCurrentWindow();
  const windowLabel = appWindow.label;

  async function apply() {
    try {
      const state = await invoke<{
        position: PositionLike;
        size: SizeLike;
      }>("get_window_state", { params: { window: windowLabel, layout } });

      await appWindow.setSize(
        new LogicalSize(state.size.width, state.size.height),
      );
      await appWindow.setPosition(
        new LogicalPosition(state.position.x, state.position.y),
      );
    } catch (err) {
      console.error("应用窗口几何失败，使用默认尺寸", err);
      try {
        await appWindow.setSize(
          new LogicalSize(fallbackSize.width, fallbackSize.height),
        );
      } catch (innerErr) {
        console.error("设置默认窗口尺寸失败", innerErr);
      }
    }
  }

  async function persist() {
    try {
      const scale = await appWindow.scaleFactor();
      // 持久化时使用内容区域尺寸，避免把包含阴影/装饰的外部尺寸写入导致下次恢复偏大
      const pos = (await appWindow.outerPosition()).toLogical(scale);
      const size = (await appWindow.innerSize()).toLogical(scale);

      await invoke("save_window_state", {
        params: { window: windowLabel, layout },
        position: { x: pos.x, y: pos.y },
        size: { width: size.width, height: size.height },
      });
    } catch (err) {
      console.error("保存窗口几何失败", err);
    }
  }

  return {
    apply,
    persist,
  };
}
