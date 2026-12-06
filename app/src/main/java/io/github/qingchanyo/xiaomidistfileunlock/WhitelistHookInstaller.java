package io.github.qingchanyo.xiaomidistfileunlock;

import android.util.Log;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.concurrent.atomic.AtomicBoolean;

import io.github.libxposed.api.XposedInterface;

/** The only changed return value is the phone model membership check. */
final class WhitelistHookInstaller {
    static final String TAG = "XiaomiDistFileUnlock";
    private final XposedInterface framework;
    private final AtomicBoolean firstBypass = new AtomicBoolean();
    private boolean installed;

    WhitelistHookInstaller(XposedInterface framework) {
        this.framework = framework;
    }

    synchronized boolean install(ClassLoader loader, String processName) {
        if (installed) {
            return true;
        }

        final Method whitelist;
        try {
            whitelist = WhitelistTarget.resolve(loader);
        } catch (ReflectiveOperationException | LinkageError | RuntimeException error) {
            framework.log(Log.WARN, TAG,
                    "UNSUPPORTED_TARGET: exact model gate not found; no hook installed.", error);
            return false;
        }

        try {
            framework.hook(whitelist)
                    .setPriority(XposedInterface.PRIORITY_DEFAULT)
                    .setExceptionMode(XposedInterface.ExceptionMode.PROTECTIVE)
                    .setId("dist-file-model-whitelist")
                    .intercept(chain -> {
                        // Preserve the original method's product-device cache and logging.
                        // Its return value alone is overridden; exceptions remain unchanged.
                        Object original = chain.proceed();
                        if (firstBypass.compareAndSet(false, true)) {
                            framework.log(Log.INFO, TAG,
                                    "WHITELIST_BYPASS: original=" + original
                                            + "; model accepted; original dependency and "
                                            + "file-access authorization checks still apply.");
                        }
                        return Boolean.TRUE;
                    });
            installed = true;
        } catch (LinkageError | RuntimeException error) {
            framework.log(Log.ERROR, TAG, "INSTALL_FAILED: model hook registration failed.", error);
            return false;
        }

        // ART may have inlined the model gate into its callers. Deoptimization changes
        // compilation only: these methods keep their original bodies and return values.
        int deoptimized = 0;
        try {
            for (Method caller : whitelist.getDeclaringClass().getDeclaredMethods()) {
                int modifiers = caller.getModifiers();
                if (!caller.equals(whitelist) && !Modifier.isAbstract(modifiers)
                        && !Modifier.isNative(modifiers) && deoptimize(caller)) {
                    deoptimized++;
                }
            }
        } catch (LinkageError | RuntimeException error) {
            framework.log(Log.WARN, TAG, "DEOPTIMIZE_WARNING: some callers remain optimized.", error);
        }

        try {
            Class<?> startup = Class.forName(WhitelistTarget.STARTUP_RUNNABLE, false, loader);
            Method run = startup.getDeclaredMethod("run");
            if (Runnable.class.isAssignableFrom(startup) && run.getReturnType() == void.class
                    && !Modifier.isStatic(run.getModifiers()) && deoptimize(run)) {
                deoptimized++;
            }
        } catch (ReflectiveOperationException | LinkageError | RuntimeException error) {
            framework.log(Log.WARN, TAG,
                    "STARTUP_CALLER_UNAVAILABLE: optional audited Runnable could not be deoptimized.");
        }

        framework.log(Log.INFO, TAG, "HOOK_INSTALLED process=" + processName
                + " deoptimizedCallers=" + deoptimized
                + "; registration alone does not confirm that phone storage is available.");
        return true;
    }

    private boolean deoptimize(Method method) {
        try {
            if (framework.deoptimize(method)) {
                return true;
            }
            framework.log(Log.WARN, TAG, "DEOPTIMIZE_WARNING: " + method.getName());
        } catch (LinkageError | RuntimeException error) {
            framework.log(Log.WARN, TAG, "DEOPTIMIZE_WARNING: " + method.getName(), error);
        }
        return false;
    }
}
