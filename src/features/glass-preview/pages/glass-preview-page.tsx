import { GlassActionButton } from "@/components/liquid-glass/glass-action-button"
import { GlassBadge } from "@/components/liquid-glass/glass-badge"
import { GlassCard } from "@/components/liquid-glass/glass-card"
import { GlassSlideToConfirm } from "@/components/liquid-glass/glass-slide-to-confirm"

/**
 * Liquid Glass 预览页（/glass-preview）。
 * 只做展示：所有数字都是演示数据，不读、不写订单数据库。
 * 玻璃需要彩色 / 流动的背景才能看出折射，所以舞台用多色渐变 + 缓慢漂移的色块；
 * 在纯白背景上玻璃几乎看不见效果。
 */
export function GlassPreviewPage() {
  return (
    <div className="flex h-full min-h-0 flex-col gap-4 overflow-y-auto pr-1">
      <div className="shrink-0 rounded-xl border bg-card px-4 py-3 text-sm leading-relaxed text-muted-foreground">
        <p className="font-medium text-foreground">Liquid Glass 预览页</p>
        <p className="mt-1">
          这里只展示玻璃组件效果，不影响任何订单数据；下面卡片里的数字均为演示数据。
          如果看不到折射、模糊或高光效果，说明当前浏览器 WebGL2
          不可用，组件会退回普通的磨砂样式。
        </p>
      </div>

      {/* 舞台：彩色渐变 + 漂移色块，玻璃的折射对象 */}
      <div className="relative min-h-[560px] shrink-0 overflow-hidden rounded-[32px]">
        <style>{`
          @keyframes glass-preview-drift-a {
            0% { transform: translate(0, 0) scale(1); }
            50% { transform: translate(90px, -50px) scale(1.15); }
            100% { transform: translate(0, 0) scale(1); }
          }
          @keyframes glass-preview-drift-b {
            0% { transform: translate(0, 0) scale(1.1); }
            50% { transform: translate(-70px, 60px) scale(0.95); }
            100% { transform: translate(0, 0) scale(1.1); }
          }
          @keyframes glass-preview-drift-c {
            0% { transform: translate(0, 0) rotate(0deg); }
            50% { transform: translate(40px, 70px) rotate(12deg); }
            100% { transform: translate(0, 0) rotate(0deg); }
          }
        `}</style>

        {/* 背景层 */}
        <div
          aria-hidden
          className="absolute inset-0"
          style={{
            background:
              "linear-gradient(135deg, #0f766e 0%, #0891b2 34%, #7c3aed 68%, #db2777 100%)",
          }}
        />
        <div
          aria-hidden
          className="absolute -left-16 top-8 size-72 rounded-full opacity-80 blur-3xl"
          style={{
            background: "#f59e0b",
            animation: "glass-preview-drift-a 14s ease-in-out infinite",
          }}
        />
        <div
          aria-hidden
          className="absolute right-0 top-1/3 size-80 rounded-full opacity-70 blur-3xl"
          style={{
            background: "#22d3ee",
            animation: "glass-preview-drift-b 18s ease-in-out infinite",
          }}
        />
        <div
          aria-hidden
          className="absolute bottom-0 left-1/3 size-72 rounded-full opacity-70 blur-3xl"
          style={{
            background: "#a3e635",
            animation: "glass-preview-drift-c 16s ease-in-out infinite",
          }}
        />

        {/* 前景内容 */}
        <div className="relative flex flex-col gap-5 p-6">
          <div className="flex flex-wrap items-center gap-2">
            <GlassBadge dotColor="#34d399">新订单</GlassBadge>
            <GlassBadge dotColor="#fbbf24">待出库</GlassBadge>
            <GlassBadge dotColor="#93c5fd">已完成</GlassBadge>
          </div>

          <div className="grid gap-5 lg:grid-cols-5">
            <GlassCard live className="p-5 lg:col-span-3">
              <p className="text-xs font-medium tracking-wide text-neutral-500">
                今日订单（演示数据）
              </p>
              <div className="mt-3 grid grid-cols-3 gap-4">
                <div>
                  <p className="text-2xl font-bold tabular-nums text-neutral-900">
                    12
                  </p>
                  <p className="mt-0.5 text-xs text-neutral-500">订单数</p>
                </div>
                <div>
                  <p className="text-2xl font-bold tabular-nums text-neutral-900">
                    1,286
                  </p>
                  <p className="mt-0.5 text-xs text-neutral-500">件数</p>
                </div>
                <div>
                  <p className="text-2xl font-bold tabular-nums text-neutral-900">
                    ¥86,400
                  </p>
                  <p className="mt-0.5 text-xs text-neutral-500">金额</p>
                </div>
              </div>
              <div className="mt-4 flex flex-wrap gap-x-5 gap-y-1 border-t border-neutral-900/10 pt-3 text-xs text-neutral-600">
                <span>新增订单 5</span>
                <span>待出库 3</span>
                <span>已完成 4</span>
              </div>
            </GlassCard>

            <GlassCard live className="p-5 lg:col-span-2">
              <p className="text-xs font-medium tracking-wide text-neutral-500">
                待处理（演示数据）
              </p>
              <ul className="mt-3 space-y-2 text-sm text-neutral-800">
                <li className="flex items-center justify-between gap-2">
                  <span className="tabular-nums">ALU20261207001</span>
                  <span className="text-xs text-neutral-500">待出库</span>
                </li>
                <li className="flex items-center justify-between gap-2">
                  <span className="tabular-nums">ALU20261207002</span>
                  <span className="text-xs text-neutral-500">待确认</span>
                </li>
                <li className="flex items-center justify-between gap-2">
                  <span className="tabular-nums">ALU20261207003</span>
                  <span className="text-xs text-neutral-500">待出库</span>
                </li>
              </ul>
              <p className="mt-3 text-xs text-neutral-500">
                待出库 3 单 · 待确认 2 单
              </p>
            </GlassCard>
          </div>

          <div className="flex flex-col gap-5">
            <div>
              <GlassActionButton
                onAction={() =>
                  new Promise<void>((resolve) => {
                    window.setTimeout(() => resolve(), 900)
                  })
                }
                pendingLabel="导出中"
                resetAfter={2500}
                successLabel="已导出"
              >
                导出订单
              </GlassActionButton>
            </div>
            <GlassSlideToConfirm
              className="max-w-md"
              onConfirm={() =>
                new Promise<void>((resolve) => {
                  window.setTimeout(() => resolve(), 900)
                })
              }
              pendingLabel="出库中"
              resetAfter={3000}
              successLabel="已出库"
            >
              滑动确认出库
            </GlassSlideToConfirm>
          </div>
        </div>
      </div>
    </div>
  )
}
