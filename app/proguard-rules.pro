-dontwarn io.github.libxposed.annotation.**

# The framework loads this exact name from META-INF/xposed/java_init.list.
# Keep its public lifecycle entry points; helpers may be optimized and renamed.
-keep,allowoptimization public class io.github.qingchanyo.xiaomidistfileunlock.FileUnlockModule {
    public <init>();
    public void onModuleLoaded(io.github.libxposed.api.XposedModuleInterface$ModuleLoadedParam);
    public void onPackageReady(io.github.libxposed.api.XposedModuleInterface$PackageReadyParam);
}
