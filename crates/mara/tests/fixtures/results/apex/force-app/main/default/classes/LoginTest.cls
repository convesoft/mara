// @mara verifies REQ-HELPER
@IsTest
private class LoginTest {
    // @mara verifies REQ-HELPER
    @TestSetup
    static void prepare() {
        insert new Account(Name = 'Setup');
    }

    // @mara verifies REQ-LOGIN
    @IsTest
    static void works() {
        System.assertEquals(1, [SELECT COUNT() FROM Account]);
    }

    // @mara verifies REQ-DENY
    @isTest static void rejectsAnUnknownUser() {
        System.assertEquals('denied', helper(), 'An unknown user is refused.');
    }

    // @mara verifies REQ-LOGIN
    static testMethod void legacy() {
        System.assertEquals('allowed', helper());
    }

    @IsTest
    // @mara verifies REQ-DENY
    static void stopsOnAnException() {
        String name;
        name.length();
    }

    // @mara verifies REQ-HELPER
    static String helper() {
        return 'allowed';
    }
}
