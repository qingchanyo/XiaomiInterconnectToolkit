package io.github.qingchanyo.xiaomidistfileunlock;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import android.content.Context;

import com.xiaomi.dist.file.service.permission.DistFilePermissionSwitchUtil;

import org.junit.Test;

import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

import io.github.libxposed.api.XposedInterface;
import io.github.libxposed.api.XposedModuleInterface;

/** Uses the actual API 102 interfaces with an in-memory framework double, not ART. */
public final class WhitelistHookInstallerTest {
    private static ClassLoader testLoader() {
        return WhitelistHookInstallerTest.class.getClassLoader();
    }

    @Test
    public void registersOnlyTheExactModelGate() {
        FakeFramework fake = new FakeFramework();
        assertTrue(new WhitelistHookInstaller(fake.api).install(testLoader(), "test"));
        assertEquals(1, fake.hookCount);
        assertEquals(WhitelistTarget.CLASS_NAME, fake.hookedMethod.getDeclaringClass().getName());
        assertEquals(WhitelistTarget.METHOD_NAME, fake.hookedMethod.getName());
        assertEquals(XposedInterface.ExceptionMode.PROTECTIVE, fake.exceptionMode);
        assertEquals("dist-file-model-whitelist", fake.hookId);
        assertFalse(DistFilePermissionSwitchUtil.isDistFileDependenceSupported(null));
        assertFalse(DistFilePermissionSwitchUtil.isDistFileEnabled(null));
        assertTrue(fake.logs.stream().anyMatch(message -> message.startsWith("HOOK_INSTALLED")));
    }

    @Test
    public void interceptorPreservesOriginalExecutionAndOverridesOnlyItsResult() throws Throwable {
        FakeFramework fake = new FakeFramework();
        new WhitelistHookInstaller(fake.api).install(testLoader(), "test");
        AtomicInteger originalCalls = new AtomicInteger();
        XposedInterface.Chain chain = (XposedInterface.Chain) Proxy.newProxyInstance(
                testLoader(), new Class<?>[]{XposedInterface.Chain.class},
                (proxy, method, arguments) -> {
                    if (method.getName().equals("proceed")) {
                        originalCalls.incrementAndGet();
                        return Boolean.FALSE;
                    }
                    throw new AssertionError("Unexpected chain access: " + method);
                });
        assertEquals(Boolean.TRUE, fake.hooker.intercept(chain));
        assertEquals(Boolean.TRUE, fake.hooker.intercept(chain));
        assertEquals(2, originalCalls.get());
        assertEquals(1, fake.logs.stream().filter(m -> m.startsWith("WHITELIST_BYPASS")).count());
    }

    @Test(expected = IllegalStateException.class)
    public void interceptorDoesNotConvertAnOriginalExceptionIntoApproval() throws Throwable {
        FakeFramework fake = new FakeFramework();
        new WhitelistHookInstaller(fake.api).install(testLoader(), "test");
        XposedInterface.Chain chain = (XposedInterface.Chain) Proxy.newProxyInstance(
                testLoader(), new Class<?>[]{XposedInterface.Chain.class},
                (proxy, method, arguments) -> {
                    throw new IllegalStateException("Original gate failure");
                });
        fake.hooker.intercept(chain);
    }

    @Test
    public void duplicateInitializationDoesNotRegisterAnotherHook() {
        FakeFramework fake = new FakeFramework();
        WhitelistHookInstaller installer = new WhitelistHookInstaller(fake.api);
        assertTrue(installer.install(testLoader(), "test"));
        int deoptimized = fake.deoptimized.size();
        assertTrue(installer.install(testLoader(), "test"));
        assertEquals(1, fake.hookCount);
        assertEquals(deoptimized, fake.deoptimized.size());
    }

    @Test
    public void deoptimizesCallersButDoesNotReplaceTheirResults() {
        FakeFramework fake = new FakeFramework();
        new WhitelistHookInstaller(fake.api).install(testLoader(), "test");
        assertEquals(3, fake.deoptimized.size());
        assertTrue(fake.deoptimized.stream().anyMatch(m -> m.getName().equals("isDistFileEnabled")));
        assertTrue(fake.deoptimized.stream().anyMatch(m -> m.getName().equals("run")));
        assertTrue(fake.deoptimized.stream().noneMatch(m -> m.getName().equals(WhitelistTarget.METHOD_NAME)));
        assertEquals(1, fake.hookCount);
    }

    @Test
    public void missingTargetLeavesTheProcessUntouched() {
        FakeFramework fake = new FakeFramework();
        assertFalse(new WhitelistHookInstaller(fake.api).install(
                hiding(WhitelistTarget.CLASS_NAME), "test"));
        assertEquals(0, fake.hookCount);
        assertTrue(fake.deoptimized.isEmpty());
        assertTrue(fake.logs.stream().anyMatch(m -> m.startsWith("UNSUPPORTED_TARGET")));
    }

    @Test
    public void missingOptionalStartupCallerDoesNotRemoveTheModelHook() {
        FakeFramework fake = new FakeFramework();
        assertTrue(new WhitelistHookInstaller(fake.api).install(
                hiding(WhitelistTarget.STARTUP_RUNNABLE), "test"));
        assertEquals(1, fake.hookCount);
        assertEquals(2, fake.deoptimized.size());
        assertTrue(fake.logs.stream().anyMatch(m -> m.startsWith("STARTUP_CALLER_UNAVAILABLE")));
    }

    @Test
    public void frameworkRegistrationFailureIsContained() {
        FakeFramework fake = new FakeFramework();
        fake.failRegistration = true;
        assertFalse(new WhitelistHookInstaller(fake.api).install(testLoader(), "test"));
        assertTrue(fake.deoptimized.isEmpty());
        assertTrue(fake.logs.stream().anyMatch(m -> m.startsWith("INSTALL_FAILED")));
    }

    @Test
    public void failedDeoptimizationIsReportedWithoutRegisteringMoreHooks() {
        FakeFramework fake = new FakeFramework();
        fake.failDeoptimization = true;
        assertTrue(new WhitelistHookInstaller(fake.api).install(testLoader(), "test"));
        assertEquals(1, fake.hookCount);
        assertTrue(fake.logs.stream().anyMatch(m -> m.startsWith("DEOPTIMIZE_WARNING")));
    }

    @Test
    public void unrelatedPackageDoesNotReadItsClassLoaderOrAccessFramework() {
        XposedModuleInterface.PackageReadyParam param =
                (XposedModuleInterface.PackageReadyParam) Proxy.newProxyInstance(testLoader(),
                        new Class<?>[]{XposedModuleInterface.PackageReadyParam.class},
                        (proxy, method, args) -> {
                            if (method.getName().equals("getPackageName")) {
                                return "com.android.settings";
                            }
                            throw new AssertionError("Unexpected access outside the declared scope");
                        });
        // No framework is attached: any attempted hook/log would also make this fail.
        new FileUnlockModule().onPackageReady(param);
    }

    @Test
    public void reflectionDoesNotTriggerTargetStaticInitialization() throws Exception {
        assertFalse(InitializationProbe.initialized);
        WhitelistTarget.resolve(InitializationSensitiveTarget.class);
        assertFalse(InitializationProbe.initialized);
    }

    @Test(expected = NoSuchMethodException.class)
    public void rejectsInstanceMethod() throws Exception {
        WhitelistTarget.resolve(InstanceTarget.class);
    }

    @Test(expected = NoSuchMethodException.class)
    public void rejectsBoxedReturnType() throws Exception {
        WhitelistTarget.resolve(BoxedTarget.class);
    }

    @Test(expected = NoSuchMethodException.class)
    public void rejectsChangedParameterList() throws Exception {
        WhitelistTarget.resolve(ChangedParameters.class);
    }

    private static ClassLoader hiding(String hiddenName) {
        return new ClassLoader(testLoader()) {
            @Override
            protected Class<?> loadClass(String name, boolean resolve) throws ClassNotFoundException {
                if (hiddenName.equals(name)) {
                    throw new ClassNotFoundException("Hidden for compatibility test");
                }
                return super.loadClass(name, resolve);
            }
        };
    }

    public static final class InstanceTarget {
        public boolean isDeviceInWhitelist(Context context) { return false; }
    }

    public static final class BoxedTarget {
        public static Boolean isDeviceInWhitelist(Context context) { return Boolean.FALSE; }
    }

    public static final class ChangedParameters {
        public static boolean isDeviceInWhitelist() { return false; }
    }

    public static final class InitializationSensitiveTarget {
        static { InitializationProbe.initialized = true; }
        public static boolean isDeviceInWhitelist(Context context) { return false; }
    }

    private static final class InitializationProbe {
        static boolean initialized;
    }

    private static final class FakeFramework {
        final List<String> logs = new ArrayList<>();
        final List<Method> deoptimized = new ArrayList<>();
        int hookCount;
        Method hookedMethod;
        XposedInterface.Hooker hooker;
        XposedInterface.ExceptionMode exceptionMode;
        String hookId;
        boolean failRegistration;
        boolean failDeoptimization;

        final XposedInterface api = (XposedInterface) Proxy.newProxyInstance(testLoader(),
                new Class<?>[]{XposedInterface.class}, (proxy, method, args) -> {
                    switch (method.getName()) {
                        case "hook":
                            hookCount++;
                            hookedMethod = (Method) args[0];
                            return builder();
                        case "deoptimize":
                            deoptimized.add((Method) args[0]);
                            return !failDeoptimization;
                        case "log":
                            logs.add((String) args[2]);
                            return null;
                        default:
                            throw new AssertionError("Unexpected framework call: " + method);
                    }
                });

        private XposedInterface.HookBuilder builder() {
            return (XposedInterface.HookBuilder) Proxy.newProxyInstance(testLoader(),
                    new Class<?>[]{XposedInterface.HookBuilder.class}, (proxy, method, args) -> {
                        switch (method.getName()) {
                            case "setPriority":
                                return proxy;
                            case "setExceptionMode":
                                exceptionMode = (XposedInterface.ExceptionMode) args[0];
                                return proxy;
                            case "setId":
                                hookId = (String) args[0];
                                return proxy;
                            case "intercept":
                                if (failRegistration) {
                                    throw new IllegalStateException("Simulated framework failure");
                                }
                                hooker = (XposedInterface.Hooker) args[0];
                                return Proxy.newProxyInstance(testLoader(),
                                        new Class<?>[]{XposedInterface.HookHandle.class},
                                        (handle, operation, parameters) -> {
                                            throw new AssertionError("Unused test handle: " + operation);
                                        });
                            default:
                                throw new AssertionError("Unexpected builder call: " + method);
                        }
                    });
        }
    }
}
