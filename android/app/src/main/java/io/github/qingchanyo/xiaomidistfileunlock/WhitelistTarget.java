package io.github.qingchanyo.xiaomidistfileunlock;

import android.content.Context;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/** Resolves one exact, audited model gate without initializing the target class. */
final class WhitelistTarget {
    static final String PACKAGE_NAME = "com.milink.service";
    static final String CLASS_NAME =
            "com.xiaomi.dist.file.service.permission.DistFilePermissionSwitchUtil";
    static final String METHOD_NAME = "isDeviceInWhitelist";

    // Audited startup Runnable in MiLink 18.2.4.1.2611101027; optional on other versions.
    static final String STARTUP_RUNNABLE = "com.xiaomi.dist.file.service.permission.d";

    private WhitelistTarget() {}

    static Method resolve(ClassLoader loader) throws ReflectiveOperationException {
        return resolve(Class.forName(CLASS_NAME, false, loader));
    }

    static Method resolve(Class<?> target) throws NoSuchMethodException {
        Method method = target.getDeclaredMethod(METHOD_NAME, Context.class);
        int modifiers = method.getModifiers();
        if (method.getReturnType() != boolean.class || !Modifier.isStatic(modifiers)
                || Modifier.isAbstract(modifiers) || Modifier.isNative(modifiers)) {
            throw new NoSuchMethodException("Unsupported model-gate signature: " + method);
        }
        method.setAccessible(true);
        return method;
    }
}
