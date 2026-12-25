import type { Member, Presence } from '@/types/presence';

const order: Presence['state'][] = ['online', 'away', 'offline'];

/** Whoever is around comes first, and names keep everyone else in a steady place. */
export function sorted(members: Member[]) {
    return members.toSorted(
        ({ presence: one }, { presence: other }) =>
            order.indexOf(one.state) - order.indexOf(other.state) || one.profile.name.localeCompare(other.profile.name),
    );
}
