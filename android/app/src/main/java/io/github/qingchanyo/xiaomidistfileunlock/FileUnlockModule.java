package io.github.qingchanyo.xiaomidistfileunlock;

import android.util.Log;

import io.github.libxposed.api.XposedModule;

/** Instantiated and attached by a Modern Xposed API 102 framework. */
public final class FileUnlockModule extends XposedModule {
    private final WhitelistHookInstaller installer = new WhitelistHookInstaller(this);
    private String processName = "unknown";

    @Override
    public void onModuleLoaded(ModuleLoadedParam param) {
        processName = param.getProcessName();
        log(Log.INFO, WhitelistHookInstaller.TAG,
                "MODULE_LOADED api=" + getApiVersion() + " process=" + processName);
    }

    @Override
    public void onPackageReady(PackageReadyParam param) {
        if (!WhitelistTarget.PACKAGE_NAME.equals(param.getPackageName())) {
            return;
        }
        // Runs before Application creation, so MiLink's startup thread sees the hook.
        installer.install(param.getClassLoader(), processName);
    }
}
