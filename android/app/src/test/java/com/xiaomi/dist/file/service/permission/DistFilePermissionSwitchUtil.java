package com.xiaomi.dist.file.service.permission;

import android.content.Context;

/** Test fixture written for this project; contains no Xiaomi implementation. */
public final class DistFilePermissionSwitchUtil {
    private static boolean isDeviceInWhitelist(Context context) {
        return false;
    }

    public static boolean isDistFileDependenceSupported(Context context) {
        return false;
    }

    public static boolean isDistFileEnabled(Context context) {
        return isDeviceInWhitelist(context) && isDistFileDependenceSupported(context);
    }
}
